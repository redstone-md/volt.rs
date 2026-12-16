use voltrs::prelude::*;

use super::rows::{Labelled, variant_names};
use crate::auth::presentation::guards::{admin, signed_in};
use crate::modules::store::inventory::application::{AdjustInput, TransferInput};
use crate::modules::store::inventory::domain::{MovementFilter, MovementKind, StockLevel, StockMovement};
use crate::modules::store::inventory::{InventoryService, Warehouse};
use crate::modules::store::shared::WithViewer;
use crate::modules::store::shared::{Page, PageQuery};

#[model]
struct WarehouseSummary {
    warehouse: Warehouse,
    skus: usize,
    on_hand: i64,
    reserved: i64,
}

#[model]
struct WarehousesPage {
    warehouses: Vec<WarehouseSummary>,
}

#[model]
struct WarehousePage {
    warehouse: Warehouse,
    warehouses: Vec<Warehouse>,
    levels: Vec<Labelled<StockLevel>>,
}

#[model]
struct MovementsQuery {
    warehouse: Option<String>,
    kind: Option<String>,
    page: Option<u64>,
}

#[model]
struct MovementsPage {
    movements: Page<Labelled<StockMovement>>,
    warehouses: Vec<Warehouse>,
}

#[model]
struct WarehouseForm {
    id: Option<String>,
    code: String,
    name: String,
    address: Option<String>,
    priority: Option<i32>,
    active: Option<bool>,
}

#[model]
struct StockForm {
    variant_id: String,
    product_id: String,
    warehouse_id: String,
    /// `receipt` adds units, `adjustment` sets the count.
    kind: String,
    quantity: i64,
    note: Option<String>,
}

#[model]
struct TransferForm {
    variant_id: String,
    product_id: String,
    from: String,
    to: String,
    quantity: i64,
    note: Option<String>,
}

#[loader("/admin/warehouses", guard = signed_in, guard = admin)]
async fn admin_warehouses(ctx: Ctx) -> Result<WithViewer<WarehousesPage>> {
    let data = admin_warehouses_data(&ctx).await?;
    WithViewer::new(&ctx, data)
}

async fn admin_warehouses_data(ctx: &Ctx) -> Result<WarehousesPage> {
    let inventory = ctx.state::<InventoryService>();
    let mut summaries = Vec::new();
    for warehouse in inventory.warehouses().await? {
        let levels = inventory.repo().levels_in(&warehouse.id).await?;
        summaries.push(WarehouseSummary {
            skus: levels.iter().filter(|l| l.on_hand > 0).count(),
            on_hand: levels.iter().map(|l| l.on_hand).sum(),
            reserved: levels.iter().map(|l| l.reserved).sum(),
            warehouse,
        });
    }
    Ok(WarehousesPage { warehouses: summaries })
}

#[loader("/admin/warehouses/[id]", guard = signed_in, guard = admin)]
async fn admin_warehouse(ctx: Ctx) -> Result<WithViewer<WarehousePage>> {
    let data = admin_warehouse_data(&ctx).await?;
    WithViewer::new(&ctx, data)
}

async fn admin_warehouse_data(ctx: &Ctx) -> Result<WarehousePage> {
    let inventory = ctx.state::<InventoryService>();
    let warehouse = inventory.warehouse(ctx.param("id").unwrap_or_default()).await?;
    let levels = inventory.repo().levels_in(&warehouse.id).await?;
    let names = variant_names(ctx, levels.iter().map(|l| l.variant_id.clone()).collect()).await?;
    let mut levels: Vec<Labelled<StockLevel>> = levels
        .into_iter()
        .map(|l| {
            let id = l.variant_id.clone();
            Labelled::new(l, &id, &names)
        })
        .collect();
    levels.sort_by(|a, b| a.sku.cmp(&b.sku));
    Ok(WarehousePage { warehouse, warehouses: inventory.warehouses().await?, levels })
}

#[loader("/admin/inventory", guard = signed_in, guard = admin)]
async fn admin_movements(ctx: Ctx) -> Result<WithViewer<MovementsPage>> {
    let data = admin_movements_data(&ctx).await?;
    WithViewer::new(&ctx, data)
}

async fn admin_movements_data(ctx: &Ctx) -> Result<MovementsPage> {
    let query: MovementsQuery = ctx.query().map_err(|_| Error::bad_request("bad query"))?;
    let inventory = ctx.state::<InventoryService>();
    let filter = MovementFilter {
        warehouse_id: query.warehouse.filter(|w| !w.is_empty()),
        variant_id: None,
        kind: query.kind.as_deref().and_then(MovementKind::parse),
        page: PageQuery::new(query.page, 50),
    };
    let movements = inventory.repo().movements(&filter).await?;
    let names = variant_names(ctx, movements.items.iter().map(|m| m.variant_id.clone()).collect()).await?;
    Ok(MovementsPage {
        movements: movements.map(|m| {
            let id = m.variant_id.clone();
            Labelled::new(m, &id, &names)
        }),
        warehouses: inventory.warehouses().await?,
    })
}

#[action(guard = signed_in, guard = admin)]
async fn save_warehouse(ctx: Ctx, input: WarehouseForm) -> Result<Warehouse> {
    let inventory = ctx.state::<InventoryService>();
    let id = input.id.filter(|id| !id.is_empty());
    let external_id = match &id {
        Some(id) => inventory.warehouse(id).await?.external_id,
        None => None,
    };
    let warehouse = Warehouse {
        id: id.unwrap_or_default(),
        code: input.code,
        name: input.name,
        address: input.address.unwrap_or_default(),
        priority: input.priority.unwrap_or(10),
        active: input.active.unwrap_or(false),
        external_id,
    };
    let saved = inventory.save_warehouse(warehouse).await?;
    ctx.revalidate_prefix("/admin/warehouses");
    Ok(saved)
}

#[action(guard = signed_in, guard = admin)]
async fn adjust_stock(ctx: Ctx, input: StockForm) -> Result<()> {
    let kind = match input.kind.as_str() {
        "receipt" => MovementKind::Receipt,
        "adjustment" => MovementKind::Adjustment,
        _ => return Err(Error::validation([("kind", "Pick receipt or adjustment")])),
    };
    ctx.state::<InventoryService>()
        .adjust(AdjustInput {
            variant_id: input.variant_id,
            product_id: input.product_id,
            warehouse_id: input.warehouse_id,
            kind,
            quantity: input.quantity,
            note: input.note.unwrap_or_default(),
        })
        .await?;
    ctx.revalidate_tag("catalog");
    Ok(())
}

#[action(guard = signed_in, guard = admin)]
async fn transfer_stock(ctx: Ctx, input: TransferForm) -> Result<()> {
    ctx.state::<InventoryService>()
        .transfer(TransferInput {
            variant_id: input.variant_id,
            product_id: input.product_id,
            from: input.from,
            to: input.to,
            quantity: input.quantity,
            note: input.note.unwrap_or_default(),
        })
        .await?;
    ctx.revalidate_tag("catalog");
    Ok(())
}
