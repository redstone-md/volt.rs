use async_trait::async_trait;
use voltrs::Result;

use super::{MovementFilter, StockChange, StockLevel, StockMovement, Warehouse};
use crate::modules::store::shared::Page;

/// Storage of warehouses, stock levels and the movement ledger. Implemented for SQL databases and MongoDB.
#[async_trait]
pub trait InventoryRepository: Send + Sync {
    async fn warehouses(&self) -> Result<Vec<Warehouse>>;
    async fn save_warehouse(&self, warehouse: &Warehouse) -> Result<()>;

    async fn levels(&self, variant_ids: &[String]) -> Result<Vec<StockLevel>>;
    async fn levels_in(&self, warehouse_id: &str) -> Result<Vec<StockLevel>>;
    /// Levels whose available stock is at or below `threshold`, lowest first.
    async fn low_stock(&self, threshold: i64, limit: u64) -> Result<Vec<StockLevel>>;
    /// Ids of products with available stock in an active warehouse.
    async fn products_in_stock(&self) -> Result<Vec<String>>;

    /// Applies every change and records a movement for each, or none of them: a change that would make on-hand or
    /// reserved stock negative, or reserve more than is on hand, fails the whole call with a conflict.
    async fn apply(&self, changes: &[StockChange]) -> Result<()>;
    async fn movements(&self, filter: &MovementFilter) -> Result<Page<StockMovement>>;
}
