use async_trait::async_trait;
use futures_util::TryStreamExt;
use mongodb::bson::{Document, doc};
use mongodb::{Collection, Database};
use voltrs::prelude::*;
use voltrs::serde::{Deserialize, Serialize};

use crate::modules::store::inventory::domain::{
    InventoryRepository, MovementFilter, StockChange, StockLevel, StockMovement, Warehouse,
};
use crate::modules::store::shared::{Page, ensure_index, mongo_error, new_id, now};

#[derive(Serialize, Deserialize)]
#[serde(crate = "voltrs::serde")]
struct WarehouseDoc {
    #[serde(rename = "_id")]
    id: String,
    #[serde(flatten)]
    warehouse: Warehouse,
}

#[derive(Serialize, Deserialize)]
#[serde(crate = "voltrs::serde")]
struct LevelDoc {
    /// `variant:warehouse`, so each pair has exactly one document.
    #[serde(rename = "_id")]
    id: String,
    #[serde(flatten)]
    level: StockLevel,
}

#[derive(Serialize, Deserialize)]
#[serde(crate = "voltrs::serde")]
struct MovementDoc {
    #[serde(rename = "_id")]
    id: String,
    #[serde(flatten)]
    movement: StockMovement,
}

/// Inventory in MongoDB. Each level changes with one guarded `$inc`; when a later change of the same call fails,
/// the earlier ones are reversed, since multi-document transactions need a replica set.
pub struct MongoInventoryRepository {
    warehouses: Collection<WarehouseDoc>,
    levels: Collection<LevelDoc>,
    movements: Collection<MovementDoc>,
}

impl MongoInventoryRepository {
    pub fn new(db: &Database) -> Self {
        Self {
            warehouses: db.collection("store_warehouses"),
            levels: db.collection("store_stock_levels"),
            movements: db.collection("store_stock_movements"),
        }
    }

    pub async fn ensure_indexes(&self) -> Result<()> {
        ensure_index(&self.warehouses, doc! { "code": 1 }, true).await?;
        ensure_index(&self.levels, doc! { "variantId": 1 }, false).await?;
        ensure_index(&self.levels, doc! { "warehouseId": 1 }, false).await?;
        ensure_index(&self.movements, doc! { "warehouseId": 1, "_id": -1 }, false).await?;
        ensure_index(&self.movements, doc! { "variantId": 1, "_id": -1 }, false).await
    }

    async fn collect_levels(&self, filter: Document) -> Result<Vec<StockLevel>> {
        let docs: Vec<LevelDoc> =
            self.levels.find(filter).await.map_err(mongo_error)?.try_collect().await.map_err(mongo_error)?;
        Ok(docs.into_iter().map(|d| d.level).collect())
    }

    /// Increments one level when the result stays valid. Returns false when it would not.
    async fn increment(&self, change: &StockChange, sign: i64) -> Result<bool> {
        let (on_hand, reserved) = (change.on_hand * sign, change.reserved * sign);
        let id = format!("{}:{}", change.variant_id, change.warehouse_id);
        let guard = doc! { "$expr": { "$and": [
            { "$gte": [{ "$add": ["$onHand", on_hand] }, 0] },
            { "$gte": [{ "$add": ["$reserved", reserved] }, 0] },
            { "$gte": [{ "$add": ["$onHand", on_hand] }, { "$add": ["$reserved", reserved] }] },
        ] } };
        let mut filter = doc! { "_id": &id };
        filter.extend(guard);
        let update = doc! { "$inc": { "onHand": on_hand, "reserved": reserved } };
        if self.levels.update_one(filter, update).await.map_err(mongo_error)?.matched_count == 1 {
            return Ok(true);
        }
        if self.levels.find_one(doc! { "_id": &id }).await.map_err(mongo_error)?.is_some() {
            return Ok(false);
        }
        if on_hand < 0 || reserved < 0 || reserved > on_hand {
            return Ok(false);
        }
        let level = StockLevel {
            variant_id: change.variant_id.clone(),
            product_id: change.product_id.clone(),
            warehouse_id: change.warehouse_id.clone(),
            on_hand,
            reserved,
        };
        self.levels.insert_one(LevelDoc { id, level }).await.map_err(mongo_error)?;
        Ok(true)
    }
}

#[async_trait]
impl InventoryRepository for MongoInventoryRepository {
    async fn warehouses(&self) -> Result<Vec<Warehouse>> {
        let docs: Vec<WarehouseDoc> =
            self.warehouses.find(doc! {}).await.map_err(mongo_error)?.try_collect().await.map_err(mongo_error)?;
        Ok(docs.into_iter().map(|d| d.warehouse).collect())
    }

    async fn save_warehouse(&self, warehouse: &Warehouse) -> Result<()> {
        let document = WarehouseDoc { id: warehouse.id.clone(), warehouse: warehouse.clone() };
        self.warehouses.replace_one(doc! { "_id": &warehouse.id }, document).upsert(true).await.map_err(mongo_error)?;
        Ok(())
    }

    async fn levels(&self, variant_ids: &[String]) -> Result<Vec<StockLevel>> {
        self.collect_levels(doc! { "variantId": { "$in": variant_ids } }).await
    }

    async fn levels_in(&self, warehouse_id: &str) -> Result<Vec<StockLevel>> {
        self.collect_levels(doc! { "warehouseId": warehouse_id }).await
    }

    async fn low_stock(&self, threshold: i64, limit: u64) -> Result<Vec<StockLevel>> {
        let mut levels = self
            .collect_levels(doc! { "$expr": { "$lte": [{ "$subtract": ["$onHand", "$reserved"] }, threshold] } })
            .await?;
        levels.sort_by_key(StockLevel::available);
        levels.truncate(limit as usize);
        Ok(levels)
    }

    async fn products_in_stock(&self) -> Result<Vec<String>> {
        let active: Vec<String> = self.warehouses().await?.into_iter().filter(|w| w.active).map(|w| w.id).collect();
        let filter = doc! {
            "warehouseId": { "$in": active },
            "$expr": { "$gt": [{ "$subtract": ["$onHand", "$reserved"] }, 0] },
        };
        let ids = self.levels.distinct("productId", filter).await.map_err(mongo_error)?;
        Ok(ids.into_iter().filter_map(|v| v.as_str().map(str::to_owned)).collect())
    }

    async fn apply(&self, changes: &[StockChange]) -> Result<()> {
        for (index, change) in changes.iter().enumerate() {
            if !self.increment(change, 1).await? {
                for done in changes[..index].iter().rev() {
                    self.increment(done, -1).await?;
                }
                return Err(Error::conflict("not enough stock"));
            }
        }
        let movements: Vec<MovementDoc> = changes
            .iter()
            .map(|c| {
                let id = new_id();
                let movement = StockMovement {
                    id: id.clone(),
                    variant_id: c.variant_id.clone(),
                    warehouse_id: c.warehouse_id.clone(),
                    kind: c.kind,
                    on_hand: c.on_hand,
                    reserved: c.reserved,
                    order_id: c.order_id.clone(),
                    note: c.note.clone(),
                    created_at: now(),
                };
                MovementDoc { id, movement }
            })
            .collect();
        if !movements.is_empty() {
            self.movements.insert_many(movements).await.map_err(mongo_error)?;
        }
        Ok(())
    }

    async fn movements(&self, filter: &MovementFilter) -> Result<Page<StockMovement>> {
        let mut query = Document::new();
        if let Some(id) = &filter.warehouse_id {
            query.insert("warehouseId", id);
        }
        if let Some(id) = &filter.variant_id {
            query.insert("variantId", id);
        }
        if let Some(kind) = filter.kind {
            query.insert("kind", kind.as_str());
        }
        let total = self.movements.count_documents(query.clone()).await.map_err(mongo_error)?;
        let cursor = self
            .movements
            .find(query)
            .sort(doc! { "_id": -1 })
            .skip(filter.page.offset())
            .limit(filter.page.per_page as i64)
            .await
            .map_err(mongo_error)?;
        let docs: Vec<MovementDoc> = cursor.try_collect().await.map_err(mongo_error)?;
        Ok(Page::new(docs.into_iter().map(|d| d.movement).collect(), filter.page, total))
    }
}
