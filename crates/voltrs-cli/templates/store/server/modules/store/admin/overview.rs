use std::collections::BTreeMap;

use voltrs::prelude::*;

use crate::auth::presentation::guards::{admin, signed_in};
use crate::modules::store::catalog::application::CatalogService;
use crate::modules::store::inventory::InventoryService;
use crate::modules::store::orders::domain::{OrderFilter, OrderStatus};
use crate::modules::store::orders::{Order, OrderService};
use crate::modules::store::shared::WithViewer;
use crate::modules::store::shared::{Money, PageQuery, StoreSettings, now};

const DAY: i64 = 24 * 60 * 60;
/// The overview covers this many days.
const DAYS: i64 = 30;

#[model]
struct DayRevenue {
    /// Unix seconds at the start of the day (UTC).
    day: i64,
    revenue: Money,
    orders: u32,
}

#[model]
struct LowStock {
    sku: String,
    title: String,
    warehouse: String,
    available: i64,
    product_id: String,
}

#[model]
struct Overview {
    revenue: Money,
    orders: u32,
    average_order: Money,
    pending: u64,
    days: Vec<DayRevenue>,
    recent: Vec<Order>,
    low_stock: Vec<LowStock>,
    currency: String,
}

#[loader("/admin/store", guard = signed_in, guard = admin)]
async fn overview(ctx: Ctx) -> Result<WithViewer<Overview>> {
    let data = overview_data(&ctx).await?;
    WithViewer::new(&ctx, data)
}

async fn overview_data(ctx: &Ctx) -> Result<Overview> {
    let orders = ctx.state::<OrderService>();
    let since = (now() / DAY - DAYS + 1) * DAY;
    let mut filter = OrderFilter::page(PageQuery::new(None, 100));
    filter.updated_since = Some(since);
    let mut recent_sales = Vec::new();
    loop {
        let page = orders.list(&filter).await?;
        let last = page.page >= page.pages;
        recent_sales.extend(page.items.into_iter().filter(|o| o.created_at >= since && o.status.is_sale()));
        if last {
            break;
        }
        filter.page = PageQuery::new(Some(filter.page.page + 1), 100);
    }
    let mut days: BTreeMap<i64, DayRevenue> = (0..DAYS)
        .map(|i| since + i * DAY)
        .map(|day| (day, DayRevenue { day, revenue: Money::ZERO, orders: 0 }))
        .collect();
    for order in &recent_sales {
        if let Some(entry) = days.get_mut(&(order.created_at / DAY * DAY)) {
            entry.revenue = entry.revenue + order.total;
            entry.orders += 1;
        }
    }
    let revenue: Money = recent_sales.iter().map(|o| o.total).sum();
    let count = recent_sales.len() as u32;
    let mut pending_filter = OrderFilter::page(PageQuery::new(None, 1));
    pending_filter.status = Some(OrderStatus::PendingPayment);
    let pending = orders.list(&pending_filter).await?.total;
    Ok(Overview {
        average_order: Money::new(if count == 0 { 0 } else { revenue.minor / i64::from(count) }),
        revenue,
        orders: count,
        pending,
        days: days.into_values().collect(),
        recent: orders.list(&OrderFilter::page(PageQuery::new(None, 6))).await?.items,
        low_stock: low_stock(ctx).await?,
        currency: ctx.state::<StoreSettings>().currency.clone(),
    })
}

async fn low_stock(ctx: &Ctx) -> Result<Vec<LowStock>> {
    let inventory = ctx.state::<InventoryService>();
    let levels = inventory.repo().low_stock(3, 8).await?;
    let warehouses = inventory.warehouses().await?;
    let ids: Vec<String> = levels.iter().map(|l| l.variant_id.clone()).collect();
    let variants = ctx.state::<CatalogService>().repo().variants(&ids).await?;
    Ok(levels
        .into_iter()
        .filter_map(|level| {
            let variant = variants.iter().find(|v| v.variant.id == level.variant_id)?;
            let warehouse = warehouses.iter().find(|w| w.id == level.warehouse_id)?;
            Some(LowStock {
                sku: variant.variant.sku.clone(),
                title: variant.product_title.clone(),
                warehouse: warehouse.name.clone(),
                available: level.available(),
                product_id: variant.product_id.clone(),
            })
        })
        .collect())
}
