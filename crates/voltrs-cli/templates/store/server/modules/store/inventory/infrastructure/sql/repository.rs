use async_trait::async_trait;
use sea_orm::ActiveValue::Set;
use sea_orm::sea_query::{Expr, ExprTrait};
use sea_orm::{
    ColumnTrait, Condition, ConnectionTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, TransactionTrait,
};
use voltrs::prelude::*;

use super::entities::{level, movement, warehouse};
use crate::modules::store::inventory::domain::{
    InventoryRepository, MovementFilter, MovementKind, StockChange, StockLevel, StockMovement, Warehouse,
};
use crate::modules::store::shared::{Page, db_error, new_id, now};

/// Inventory in SQLite, PostgreSQL or MySQL. Stock changes run in one transaction with guarded updates.
pub struct SqlInventoryRepository {
    db: DatabaseConnection,
}

impl SqlInventoryRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// Applies one change. The update only matches when the result stays valid, so concurrent checkouts cannot
    /// oversell: the second one finds no row to update and fails.
    async fn apply_one(db: &impl ConnectionTrait, change: &StockChange) -> Result<()> {
        let key = (change.variant_id.clone(), change.warehouse_id.clone());
        let existing = level::Entity::find_by_id(key).one(db).await.map_err(db_error)?;
        if existing.is_none() {
            if change.on_hand < 0 || change.reserved < 0 || change.reserved > change.on_hand {
                return Err(Error::conflict("not enough stock"));
            }
            let row = level::ActiveModel {
                variant_id: Set(change.variant_id.clone()),
                warehouse_id: Set(change.warehouse_id.clone()),
                product_id: Set(change.product_id.clone()),
                on_hand: Set(change.on_hand),
                reserved: Set(change.reserved),
            };
            level::Entity::insert(row).exec(db).await.map_err(db_error)?;
        } else {
            let on_hand = Expr::col(level::Column::OnHand).add(change.on_hand);
            let reserved = Expr::col(level::Column::Reserved).add(change.reserved);
            let result = level::Entity::update_many()
                .col_expr(level::Column::OnHand, on_hand.clone())
                .col_expr(level::Column::Reserved, reserved.clone())
                .filter(level::Column::VariantId.eq(&change.variant_id))
                .filter(level::Column::WarehouseId.eq(&change.warehouse_id))
                .filter(on_hand.clone().gte(0))
                .filter(reserved.clone().gte(0))
                .filter(on_hand.gte(reserved))
                .exec(db)
                .await
                .map_err(db_error)?;
            if result.rows_affected == 0 {
                return Err(Error::conflict("not enough stock"));
            }
        }
        let row = movement::ActiveModel {
            id: Set(new_id()),
            variant_id: Set(change.variant_id.clone()),
            warehouse_id: Set(change.warehouse_id.clone()),
            kind: Set(change.kind.as_str().to_owned()),
            on_hand: Set(change.on_hand),
            reserved: Set(change.reserved),
            order_id: Set(change.order_id.clone()),
            note: Set(change.note.clone()),
            created_at: Set(now()),
        };
        movement::Entity::insert(row).exec(db).await.map_err(db_error)?;
        Ok(())
    }
}

fn warehouse_from(m: warehouse::Model) -> Warehouse {
    Warehouse {
        id: m.id,
        code: m.code,
        name: m.name,
        address: m.address,
        priority: m.priority,
        active: m.active,
        external_id: m.external_id,
    }
}

fn level_from(m: level::Model) -> StockLevel {
    StockLevel {
        variant_id: m.variant_id,
        product_id: m.product_id,
        warehouse_id: m.warehouse_id,
        on_hand: m.on_hand,
        reserved: m.reserved,
    }
}

#[async_trait]
impl InventoryRepository for SqlInventoryRepository {
    async fn warehouses(&self) -> Result<Vec<Warehouse>> {
        let models = warehouse::Entity::find().all(&self.db).await.map_err(db_error)?;
        Ok(models.into_iter().map(warehouse_from).collect())
    }

    async fn save_warehouse(&self, w: &Warehouse) -> Result<()> {
        let model = warehouse::ActiveModel {
            id: Set(w.id.clone()),
            code: Set(w.code.clone()),
            name: Set(w.name.clone()),
            address: Set(w.address.clone()),
            priority: Set(w.priority),
            active: Set(w.active),
            external_id: Set(w.external_id.clone()),
        };
        if warehouse::Entity::find_by_id(&w.id).one(&self.db).await.map_err(db_error)?.is_some() {
            warehouse::Entity::update(model).exec(&self.db).await.map_err(db_error)?;
        } else {
            warehouse::Entity::insert(model).exec(&self.db).await.map_err(db_error)?;
        }
        Ok(())
    }

    async fn levels(&self, variant_ids: &[String]) -> Result<Vec<StockLevel>> {
        let rows = level::Entity::find()
            .filter(level::Column::VariantId.is_in(variant_ids.to_vec()))
            .all(&self.db)
            .await
            .map_err(db_error)?;
        Ok(rows.into_iter().map(level_from).collect())
    }

    async fn levels_in(&self, warehouse_id: &str) -> Result<Vec<StockLevel>> {
        let rows = level::Entity::find().filter(level::Column::WarehouseId.eq(warehouse_id)).all(&self.db).await;
        Ok(rows.map_err(db_error)?.into_iter().map(level_from).collect())
    }

    async fn low_stock(&self, threshold: i64, limit: u64) -> Result<Vec<StockLevel>> {
        let available = Expr::col(level::Column::OnHand).sub(Expr::col(level::Column::Reserved));
        let rows = level::Entity::find()
            .filter(available.clone().lte(threshold))
            .order_by_asc(available)
            .limit(limit)
            .all(&self.db)
            .await
            .map_err(db_error)?;
        Ok(rows.into_iter().map(level_from).collect())
    }

    async fn products_in_stock(&self) -> Result<Vec<String>> {
        let active: Vec<String> = warehouse::Entity::find()
            .select_only()
            .column(warehouse::Column::Id)
            .filter(warehouse::Column::Active.eq(true))
            .into_tuple()
            .all(&self.db)
            .await
            .map_err(db_error)?;
        let available = Expr::col(level::Column::OnHand).sub(Expr::col(level::Column::Reserved));
        let ids: Vec<String> = level::Entity::find()
            .select_only()
            .column(level::Column::ProductId)
            .distinct()
            .filter(level::Column::WarehouseId.is_in(active))
            .filter(available.gt(0))
            .into_tuple()
            .all(&self.db)
            .await
            .map_err(db_error)?;
        Ok(ids)
    }

    async fn apply(&self, changes: &[StockChange]) -> Result<()> {
        let tx = self.db.begin().await.map_err(db_error)?;
        for change in changes {
            Self::apply_one(&tx, change).await?;
        }
        tx.commit().await.map_err(db_error)
    }

    async fn movements(&self, filter: &MovementFilter) -> Result<Page<StockMovement>> {
        let mut condition = Condition::all();
        if let Some(id) = &filter.warehouse_id {
            condition = condition.add(movement::Column::WarehouseId.eq(id));
        }
        if let Some(id) = &filter.variant_id {
            condition = condition.add(movement::Column::VariantId.eq(id));
        }
        if let Some(kind) = filter.kind {
            condition = condition.add(movement::Column::Kind.eq(kind.as_str()));
        }
        let select = movement::Entity::find().filter(condition).order_by_desc(movement::Column::Id);
        let total = select.clone().count(&self.db).await.map_err(db_error)?;
        let rows =
            select.offset(filter.page.offset()).limit(filter.page.per_page).all(&self.db).await.map_err(db_error)?;
        let items = rows
            .into_iter()
            .map(|m| StockMovement {
                kind: MovementKind::parse(&m.kind).unwrap_or(MovementKind::Adjustment),
                id: m.id,
                variant_id: m.variant_id,
                warehouse_id: m.warehouse_id,
                on_hand: m.on_hand,
                reserved: m.reserved,
                order_id: m.order_id,
                note: m.note,
                created_at: m.created_at,
            })
            .collect();
        Ok(Page::new(items, filter.page, total))
    }
}
