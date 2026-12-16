use async_trait::async_trait;
use futures_util::TryStreamExt;
use mongodb::bson::{Document, doc};
use mongodb::{Collection, Database};
use voltrs::Result;
use voltrs::serde::{Deserialize, Serialize};

use crate::modules::store::orders::domain::{Order, OrderFilter, OrderRepository, OrderStatus};
use crate::modules::store::shared::{Page, contains, ensure_index, mongo_error};

#[derive(Serialize, Deserialize)]
#[serde(crate = "voltrs::serde")]
struct OrderDoc {
    #[serde(rename = "_id")]
    id: String,
    #[serde(flatten)]
    order: Order,
}

/// Orders in MongoDB, one document each.
pub struct MongoOrderRepository {
    orders: Collection<OrderDoc>,
}

impl MongoOrderRepository {
    pub fn new(db: &Database) -> Self {
        Self { orders: db.collection("store_orders") }
    }

    pub async fn ensure_indexes(&self) -> Result<()> {
        ensure_index(&self.orders, doc! { "number": 1 }, true).await?;
        ensure_index(&self.orders, doc! { "payments.reference": 1 }, false).await?;
        ensure_index(&self.orders, doc! { "userId": 1, "createdAt": -1 }, false).await?;
        ensure_index(&self.orders, doc! { "status": 1, "createdAt": -1 }, false).await?;
        ensure_index(&self.orders, doc! { "updatedAt": 1 }, false).await
    }

    async fn one(&self, filter: Document) -> Result<Option<Order>> {
        Ok(self.orders.find_one(filter).await.map_err(mongo_error)?.map(|d| d.order))
    }

    async fn many(&self, filter: Document, sort: Document, skip: u64, limit: Option<i64>) -> Result<Vec<Order>> {
        let mut find = self.orders.find(filter).sort(sort).skip(skip);
        if let Some(limit) = limit {
            find = find.limit(limit);
        }
        let docs: Vec<OrderDoc> = find.await.map_err(mongo_error)?.try_collect().await.map_err(mongo_error)?;
        Ok(docs.into_iter().map(|d| d.order).collect())
    }
}

#[async_trait]
impl OrderRepository for MongoOrderRepository {
    async fn insert(&self, order: &Order) -> Result<()> {
        self.orders.insert_one(OrderDoc { id: order.id.clone(), order: order.clone() }).await.map_err(mongo_error)?;
        Ok(())
    }

    async fn update(&self, order: &Order) -> Result<()> {
        let document = OrderDoc { id: order.id.clone(), order: order.clone() };
        self.orders.replace_one(doc! { "_id": &order.id }, document).await.map_err(mongo_error)?;
        Ok(())
    }

    async fn find(&self, id: &str) -> Result<Option<Order>> {
        self.one(doc! { "_id": id }).await
    }

    async fn find_by_number(&self, number: &str) -> Result<Option<Order>> {
        self.one(doc! { "number": number.to_uppercase() }).await
    }

    async fn find_by_payment(&self, provider: &str, reference: &str) -> Result<Option<Order>> {
        self.one(doc! { "paymentProvider": provider, "payments.reference": reference }).await
    }

    async fn list(&self, filter: &OrderFilter) -> Result<Page<Order>> {
        let mut query = Document::new();
        if let Some(status) = filter.status {
            query.insert("status", status.as_str());
        }
        if let Some(user_id) = &filter.user_id {
            query.insert("userId", user_id);
        }
        if let Some(since) = filter.updated_since {
            query.insert("updatedAt", doc! { "$gte": since });
        }
        if let Some(text) = filter.text.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
            query.insert("$or", vec![doc! { "number": contains(text) }, doc! { "email": contains(text) }]);
        }
        let total = self.orders.count_documents(query.clone()).await.map_err(mongo_error)?;
        let sort = doc! { "createdAt": -1, "_id": -1 };
        let items = self.many(query, sort, filter.page.offset(), Some(filter.page.per_page as i64)).await?;
        Ok(Page::new(items, filter.page, total))
    }

    async fn pending_before(&self, before: i64) -> Result<Vec<Order>> {
        let filter = doc! { "status": OrderStatus::PendingPayment.as_str(), "createdAt": { "$lt": before } };
        self.many(filter, doc! { "createdAt": 1 }, 0, None).await
    }
}
