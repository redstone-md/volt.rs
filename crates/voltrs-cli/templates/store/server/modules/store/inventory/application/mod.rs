mod operations;
mod stock;

pub use operations::{AdjustInput, TransferInput};
pub use stock::{OrderLineRequest, VariantStock};

use std::sync::Arc;

use voltrs::prelude::*;

use super::domain::{InventoryRepository, Warehouse};
use crate::modules::store::shared::new_id;

/// Use cases of the inventory. Registered as app state.
#[derive(Clone)]
pub struct InventoryService {
    repo: Arc<dyn InventoryRepository>,
}

impl InventoryService {
    pub fn new(repo: Arc<dyn InventoryRepository>) -> Self {
        Self { repo }
    }

    pub fn repo(&self) -> &dyn InventoryRepository {
        self.repo.as_ref()
    }

    pub async fn warehouses(&self) -> Result<Vec<Warehouse>> {
        let mut warehouses = self.repo.warehouses().await?;
        warehouses.sort_by_key(|w| (w.priority, w.code.clone()));
        Ok(warehouses)
    }

    pub async fn warehouse(&self, id: &str) -> Result<Warehouse> {
        self.repo.warehouses().await?.into_iter().find(|w| w.id == id).ok_or_else(not_found)
    }

    /// Creates or updates a warehouse; codes are unique and case-insensitive.
    pub async fn save_warehouse(&self, mut warehouse: Warehouse) -> Result<Warehouse> {
        warehouse.code = warehouse.code.trim().to_uppercase();
        warehouse.name = warehouse.name.trim().to_owned();
        let mut errors = Vec::new();
        if warehouse.code.is_empty() || warehouse.code.len() > 32 {
            errors.push(("code", "Enter a code of up to 32 characters"));
        }
        if warehouse.name.is_empty() {
            errors.push(("name", "Enter a name"));
        }
        if !errors.is_empty() {
            return Err(Error::validation(errors));
        }
        if warehouse.id.is_empty() {
            warehouse.id = new_id();
        }
        let existing = self.repo.warehouses().await?;
        if existing.iter().any(|w| w.code == warehouse.code && w.id != warehouse.id) {
            return Err(Error::validation([("code", "Another warehouse uses this code")]));
        }
        self.repo.save_warehouse(&warehouse).await?;
        Ok(warehouse)
    }
}
