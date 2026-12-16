use voltrs::prelude::*;
use voltrs::serde::de::DeserializeOwned;

use super::auth::api_key;
use crate::modules::store::exchange::ImportService;
use crate::modules::store::exchange::application::MAX_BATCH;
use crate::modules::store::exchange::domain::{
    CategoryRecord, ImportReport, PriceRecord, ProductRecord, StockRecord, WarehouseRecord,
};
use crate::modules::store::orders::domain::OrderFilter;
use crate::modules::store::orders::{Order, OrderService};
use crate::modules::store::shared::{Page, PageQuery};

/// Reads a JSON array body of at most `MAX_BATCH` records.
fn batch<T: DeserializeOwned>(ctx: &Ctx) -> Result<Vec<T>> {
    let records: Vec<T> = ctx.json()?;
    if records.len() > MAX_BATCH {
        return Err(Error::bad_request(format!("send at most {MAX_BATCH} records per request")));
    }
    Ok(records)
}

fn import_service(ctx: &Ctx) -> &ImportService {
    ctx.state::<ImportService>()
}

#[put("/api/exchange/v1/categories", guard = api_key)]
async fn import_categories(ctx: Ctx) -> Result<Json<ImportReport>> {
    let records: Vec<CategoryRecord> = batch(&ctx)?;
    let report = import_service(&ctx).categories(records).await?;
    ctx.revalidate_tag("catalog");
    Ok(Json(report))
}

#[put("/api/exchange/v1/products", guard = api_key)]
async fn import_products(ctx: Ctx) -> Result<Json<ImportReport>> {
    let records: Vec<ProductRecord> = batch(&ctx)?;
    let report = import_service(&ctx).products(records).await?;
    ctx.revalidate_tag("catalog");
    Ok(Json(report))
}

#[put("/api/exchange/v1/warehouses", guard = api_key)]
async fn import_warehouses(ctx: Ctx) -> Result<Json<ImportReport>> {
    let records: Vec<WarehouseRecord> = batch(&ctx)?;
    Ok(Json(import_service(&ctx).warehouses(records).await?))
}

#[put("/api/exchange/v1/stock", guard = api_key)]
async fn import_stock(ctx: Ctx) -> Result<Json<ImportReport>> {
    let records: Vec<StockRecord> = batch(&ctx)?;
    let report = import_service(&ctx).stock(records).await?;
    ctx.revalidate_tag("catalog");
    Ok(Json(report))
}

#[put("/api/exchange/v1/prices", guard = api_key)]
async fn import_prices(ctx: Ctx) -> Result<Json<ImportReport>> {
    let records: Vec<PriceRecord> = batch(&ctx)?;
    let report = import_service(&ctx).prices(records).await?;
    ctx.revalidate_tag("catalog");
    Ok(Json(report))
}

#[model]
struct OrdersQuery {
    /// Unix seconds; orders changed at or after it.
    since: Option<i64>,
    page: Option<u64>,
}

/// Orders changed since `since`, newest first, for an outside system to pick up; page through `pages`.
#[get("/api/exchange/v1/orders", guard = api_key)]
async fn export_orders(ctx: Ctx) -> Result<Json<Page<Order>>> {
    let query: OrdersQuery = ctx.query().map_err(|_| Error::bad_request("bad query"))?;
    let mut filter = OrderFilter::page(PageQuery::new(query.page, 100));
    filter.updated_since = query.since;
    Ok(Json(ctx.state::<OrderService>().list(&filter).await?))
}
