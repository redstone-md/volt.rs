use voltrs::prelude::*;

use crate::auth::presentation::guards::{admin, signed_in};
use crate::modules::store::inventory::{InventoryService, Warehouse};
use crate::modules::store::orders::application::OrderService;
use crate::modules::store::orders::domain::{Order, OrderFilter, OrderStatus};
use crate::modules::store::shared::WithViewer;
use crate::modules::store::shared::{Page, PageQuery};

#[model]
struct OrdersQuery {
    status: Option<String>,
    q: Option<String>,
    page: Option<u64>,
}

#[model]
struct AdminOrders {
    orders: Page<Order>,
    statuses: Vec<OrderStatus>,
}

#[model]
struct AdminOrder {
    order: Order,
    /// Statuses the order may move to now.
    next: Vec<OrderStatus>,
    warehouses: Vec<Warehouse>,
}

#[model]
struct StatusForm {
    id: String,
    status: OrderStatus,
}

#[loader("/admin/orders", guard = signed_in, guard = admin)]
async fn admin_orders(ctx: Ctx) -> Result<WithViewer<AdminOrders>> {
    let data = admin_orders_data(&ctx).await?;
    WithViewer::new(&ctx, data)
}

async fn admin_orders_data(ctx: &Ctx) -> Result<AdminOrders> {
    let query: OrdersQuery = ctx.query().map_err(|_| Error::bad_request("bad query"))?;
    let mut filter = OrderFilter::page(PageQuery::new(query.page, 20));
    filter.status = query.status.as_deref().and_then(OrderStatus::parse);
    filter.text = query.q;
    Ok(AdminOrders { orders: ctx.state::<OrderService>().list(&filter).await?, statuses: OrderStatus::ALL.to_vec() })
}

#[loader("/admin/orders/[id]", guard = signed_in, guard = admin)]
async fn admin_order(ctx: Ctx) -> Result<WithViewer<AdminOrder>> {
    let data = admin_order_data(&ctx).await?;
    WithViewer::new(&ctx, data)
}

async fn admin_order_data(ctx: &Ctx) -> Result<AdminOrder> {
    let order = ctx.state::<OrderService>().get(ctx.param("id").unwrap_or_default()).await?;
    let next = OrderStatus::ALL.into_iter().filter(|s| order.status.can_become(*s)).collect();
    Ok(AdminOrder { order, next, warehouses: ctx.state::<InventoryService>().warehouses().await? })
}

#[action(guard = signed_in, guard = admin)]
async fn set_order_status(ctx: Ctx, input: StatusForm) -> Result<Order> {
    let order = ctx.state::<OrderService>().change_status(&input.id, input.status).await?;
    ctx.revalidate_prefix("/admin/orders");
    ctx.revalidate_tag("catalog");
    Ok(order)
}
