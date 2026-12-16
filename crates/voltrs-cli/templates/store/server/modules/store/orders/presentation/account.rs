use voltrs::prelude::*;

use super::checkout::LAST_ORDER_COOKIE;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::modules::store::orders::application::OrderService;
use crate::modules::store::orders::domain::{Order, OrderFilter};
use crate::modules::store::shared::WithViewer;
use crate::modules::store::shared::{Page, PageQuery, visitor};

#[model]
struct PageQueryParams {
    page: Option<u64>,
}

/// An order's page, for its customer: the account that placed it, or the browser that placed it as a guest.
#[loader("/orders/[number]")]
async fn order_page(ctx: Ctx) -> Result<Order> {
    let number = ctx.param("number").unwrap_or_default();
    let order = ctx.state::<OrderService>().repo().find_by_number(number).await?.ok_or_else(not_found)?;
    let user = visitor(&ctx).await?;
    let owner = user.is_some_and(|u| order.user_id.as_deref() == Some(u.id.as_str()));
    let placed_here = ctx.private_cookie(LAST_ORDER_COOKIE).as_deref() == Some(order.id.as_str());
    if owner || placed_here { Ok(order) } else { Err(not_found()) }
}

#[loader("/account/orders", guard = signed_in)]
async fn account_orders(ctx: Ctx) -> Result<WithViewer<Page<Order>>> {
    let data = account_orders_data(&ctx).await?;
    WithViewer::new(&ctx, data)
}

async fn account_orders_data(ctx: &Ctx) -> Result<Page<Order>> {
    let user = current_user(ctx)?;
    let query: PageQueryParams = ctx.query().unwrap_or(PageQueryParams { page: None });
    let mut filter = OrderFilter::page(PageQuery::new(query.page, 10));
    filter.user_id = Some(user.id);
    ctx.state::<OrderService>().list(&filter).await
}
