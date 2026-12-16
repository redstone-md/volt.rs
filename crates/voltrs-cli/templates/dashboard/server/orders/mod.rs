//! Orders: the overview numbers, the filterable list and status changes.

pub mod store;

use voltrs::prelude::*;

use store::{Order, OrderStore, Status};

const PAGE_SIZE: usize = 10;

#[model]
struct DailyRevenue {
    day: u32,
    cents: u64,
}

#[model]
struct Overview {
    revenue_cents: u64,
    orders: u32,
    pending: u32,
    refund_rate: f64,
    daily: Vec<DailyRevenue>,
    recent: Vec<Order>,
}

#[model]
struct OrderPage {
    orders: Vec<Order>,
    total: u32,
    page: u32,
    pages: u32,
    status: Option<Status>,
    query: String,
}

/// Query string of `/orders`; unknown or malformed values fall back to no filter.
#[model]
#[derive(Default)]
struct OrderFilter {
    status: Option<Status>,
    q: Option<String>,
    page: Option<u32>,
}

#[model]
struct ChangeStatus {
    id: u32,
    status: Status,
}

#[loader("/")]
async fn overview(ctx: Ctx) -> Result<Overview> {
    let orders = ctx.state::<OrderStore>().all()?;
    let counted: Vec<&Order> = orders.iter().filter(|o| o.status != Status::Refunded).collect();
    let refunded = orders.len() - counted.len();
    let daily = (1..=30)
        .map(|day| DailyRevenue { day, cents: counted.iter().filter(|o| o.day == day).map(|o| o.amount_cents).sum() })
        .collect();
    let mut recent = orders.clone();
    recent.sort_by_key(|o| std::cmp::Reverse(o.id));
    recent.truncate(5);
    Ok(Overview {
        revenue_cents: counted.iter().map(|o| o.amount_cents).sum(),
        orders: orders.len() as u32,
        pending: orders.iter().filter(|o| o.status == Status::Pending).count() as u32,
        refund_rate: if orders.is_empty() { 0.0 } else { refunded as f64 / orders.len() as f64 },
        daily,
        recent,
    })
}

#[loader("/orders")]
async fn orders(ctx: Ctx) -> Result<OrderPage> {
    let filter: OrderFilter = ctx.query().unwrap_or_default();
    let query = filter.q.unwrap_or_default().trim().to_owned();
    let needle = query.to_lowercase();
    let matching: Vec<Order> = ctx
        .state::<OrderStore>()
        .all()?
        .into_iter()
        .filter(|o| filter.status.is_none_or(|s| o.status == s))
        .filter(|o| needle.is_empty() || o.customer.to_lowercase().contains(&needle) || o.email.contains(&needle))
        .collect();
    let pages = matching.len().div_ceil(PAGE_SIZE).max(1) as u32;
    let page = filter.page.unwrap_or(1).clamp(1, pages);
    let orders = matching.iter().skip((page as usize - 1) * PAGE_SIZE).take(PAGE_SIZE).cloned().collect();
    Ok(OrderPage { orders, total: matching.len() as u32, page, pages, status: filter.status, query })
}

#[loader("/orders/[id]")]
async fn order(ctx: Ctx) -> Result<Order> {
    ctx.state::<OrderStore>().find(ctx.param_as("id")?)
}

#[action]
async fn change_status(ctx: Ctx, input: ChangeStatus) -> Result<Order> {
    let order = ctx.state::<OrderStore>().set_status(input.id, input.status)?;
    // The overview and the list show statuses too; refresh them on the client.
    ctx.revalidate_path("/");
    ctx.revalidate_prefix("/orders");
    Ok(order)
}
