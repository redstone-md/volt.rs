use async_trait::async_trait;
use voltrs::Result;

use super::{Order, OrderStatus};
use crate::modules::store::shared::{Page, PageQuery};

#[derive(Clone, Debug)]
pub struct OrderFilter {
    pub status: Option<OrderStatus>,
    /// Matches the order number or the customer's email.
    pub text: Option<String>,
    pub user_id: Option<String>,
    /// Orders changed at or after this Unix time, for exchange pick-up and reports.
    pub updated_since: Option<i64>,
    pub page: PageQuery,
}

impl OrderFilter {
    pub fn page(page: PageQuery) -> Self {
        Self { status: None, text: None, user_id: None, updated_since: None, page }
    }
}

/// Storage of orders. An order is saved whole: lines, address and payments travel with it.
#[async_trait]
pub trait OrderRepository: Send + Sync {
    async fn insert(&self, order: &Order) -> Result<()>;
    async fn update(&self, order: &Order) -> Result<()>;
    async fn find(&self, id: &str) -> Result<Option<Order>>;
    async fn find_by_number(&self, number: &str) -> Result<Option<Order>>;
    async fn find_by_payment(&self, provider: &str, reference: &str) -> Result<Option<Order>>;
    /// Newest first.
    async fn list(&self, filter: &OrderFilter) -> Result<Page<Order>>;
    /// Orders still `pending_payment` that were created before `before`, oldest first.
    async fn pending_before(&self, before: i64) -> Result<Vec<Order>>;
}
