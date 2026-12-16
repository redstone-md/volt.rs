mod catalog_import;
mod keys;
mod stock_import;

pub use keys::{ApiKeyService, CreatedKey};

use crate::modules::store::catalog::application::CatalogService;
use crate::modules::store::inventory::InventoryService;

/// Most records accepted in one call, so one request cannot hold the server for minutes.
pub const MAX_BATCH: usize = 1_000;

/// Import use cases shared by the JSON API and CommerceML.
#[derive(Clone)]
pub struct ImportService {
    catalog: CatalogService,
    inventory: InventoryService,
}

impl ImportService {
    pub fn new(catalog: CatalogService, inventory: InventoryService) -> Self {
        Self { catalog, inventory }
    }
}
