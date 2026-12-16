use async_trait::async_trait;
use sea_orm::ActiveValue::Set;
use sea_orm::sea_query::{Expr, ExprTrait, Func};
use sea_orm::{
    ColumnTrait, Condition, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect,
};
use voltrs::prelude::*;

use super::entity::{ActiveModel, Column, Entity, Model};
use crate::modules::store::orders::domain::{Order, OrderFilter, OrderRepository, OrderStatus};
use crate::modules::store::shared::{Page, db_error};

/// Orders in SQLite, PostgreSQL or MySQL.
pub struct SqlOrderRepository {
    db: DatabaseConnection,
}

impl SqlOrderRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    async fn one(&self, condition: Condition) -> Result<Option<Order>> {
        let found = Entity::find().filter(condition).one(&self.db).await.map_err(db_error)?;
        found.map(order_from).transpose()
    }
}

fn json<T: voltrs::serde::Serialize>(value: &T) -> Result<String> {
    serde_json::to_string(value).map_err(|_| Error::internal("order encoding failed"))
}

fn order_to(order: &Order) -> Result<ActiveModel> {
    Ok(ActiveModel {
        id: Set(order.id.clone()),
        number: Set(order.number.clone()),
        user_id: Set(order.user_id.clone()),
        email: Set(order.email.clone()),
        status: Set(order.status.as_str().to_owned()),
        lines: Set(json(&order.lines)?),
        address: Set(json(&order.address)?),
        shipping_method: Set(order.shipping_method.clone()),
        subtotal: Set(order.subtotal.minor),
        shipping: Set(order.shipping.minor),
        total: Set(order.total.minor),
        currency: Set(order.currency.clone()),
        payment_provider: Set(order.payment_provider.clone()),
        payment_reference: Set(order.payments.last().map(|p| p.reference.clone()).unwrap_or_default()),
        payments: Set(json(&order.payments)?),
        note: Set(order.note.clone()),
        created_at: Set(order.created_at),
        updated_at: Set(order.updated_at),
    })
}

fn order_from(m: Model) -> Result<Order> {
    let decode = |_| Error::internal("order decoding failed");
    Ok(Order {
        status: OrderStatus::parse(&m.status).ok_or_else(|| Error::internal("unknown order status"))?,
        lines: serde_json::from_str(&m.lines).map_err(decode)?,
        address: serde_json::from_str(&m.address).map_err(decode)?,
        payments: serde_json::from_str(&m.payments).map_err(decode)?,
        subtotal: crate::modules::store::shared::Money::new(m.subtotal),
        shipping: crate::modules::store::shared::Money::new(m.shipping),
        total: crate::modules::store::shared::Money::new(m.total),
        id: m.id,
        number: m.number,
        user_id: m.user_id,
        email: m.email,
        shipping_method: m.shipping_method,
        currency: m.currency,
        payment_provider: m.payment_provider,
        note: m.note,
        created_at: m.created_at,
        updated_at: m.updated_at,
    })
}

#[async_trait]
impl OrderRepository for SqlOrderRepository {
    async fn insert(&self, order: &Order) -> Result<()> {
        Entity::insert(order_to(order)?).exec(&self.db).await.map_err(db_error)?;
        Ok(())
    }

    async fn update(&self, order: &Order) -> Result<()> {
        Entity::update(order_to(order)?).exec(&self.db).await.map_err(db_error)?;
        Ok(())
    }

    async fn find(&self, id: &str) -> Result<Option<Order>> {
        self.one(Condition::all().add(Column::Id.eq(id))).await
    }

    async fn find_by_number(&self, number: &str) -> Result<Option<Order>> {
        self.one(Condition::all().add(Column::Number.eq(number.to_uppercase()))).await
    }

    async fn find_by_payment(&self, provider: &str, reference: &str) -> Result<Option<Order>> {
        self.one(Condition::all().add(Column::PaymentProvider.eq(provider)).add(Column::PaymentReference.eq(reference)))
            .await
    }

    async fn list(&self, filter: &OrderFilter) -> Result<Page<Order>> {
        let mut condition = Condition::all();
        if let Some(status) = filter.status {
            condition = condition.add(Column::Status.eq(status.as_str()));
        }
        if let Some(user_id) = &filter.user_id {
            condition = condition.add(Column::UserId.eq(user_id));
        }
        if let Some(since) = filter.updated_since {
            condition = condition.add(Column::UpdatedAt.gte(since));
        }
        if let Some(text) = filter.text.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
            let pattern = format!("%{}%", text.to_lowercase());
            condition = condition.add(
                Condition::any()
                    .add(Expr::expr(Func::lower(Expr::col(Column::Number))).like(&pattern))
                    .add(Expr::expr(Func::lower(Expr::col(Column::Email))).like(&pattern)),
            );
        }
        let select = Entity::find().filter(condition).order_by_desc(Column::CreatedAt).order_by_desc(Column::Id);
        let total = select.clone().count(&self.db).await.map_err(db_error)?;
        let rows =
            select.offset(filter.page.offset()).limit(filter.page.per_page).all(&self.db).await.map_err(db_error)?;
        let items = rows.into_iter().map(order_from).collect::<Result<Vec<_>>>()?;
        Ok(Page::new(items, filter.page, total))
    }

    async fn pending_before(&self, before: i64) -> Result<Vec<Order>> {
        let rows = Entity::find()
            .filter(Column::Status.eq(OrderStatus::PendingPayment.as_str()))
            .filter(Column::CreatedAt.lt(before))
            .order_by_asc(Column::CreatedAt)
            .all(&self.db)
            .await
            .map_err(db_error)?;
        rows.into_iter().map(order_from).collect()
    }
}
