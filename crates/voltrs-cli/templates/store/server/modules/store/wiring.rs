use std::sync::Arc;

use voltrs::App;

use super::cart::{CacheCartStore, CartService};
use super::catalog::CatalogRepository;
use super::catalog::application::CatalogService;
use super::exchange::{ApiKeyRepository, ApiKeyService, ImportService};
use super::inventory::{InventoryRepository, InventoryService};
use super::orders::{CheckoutService, OrderRepository, OrderService};
use super::payments::PaymentRegistry;
use super::shared::StoreSettings;
use super::{catalog, exchange, inventory, orders};
use crate::app::Services;
use crate::db::Database;

/// Builds the store's repositories for the configured database and the services on top of them.
pub struct Wiring {
    catalog: CatalogService,
    inventory: InventoryService,
    orders: Arc<dyn OrderRepository>,
    keys: Arc<dyn ApiKeyRepository>,
    cache: crate::cache::Cache,
    payments: PaymentRegistry,
    currency: String,
}

impl Wiring {
    pub fn new(services: &Services, settings: &StoreSettings) -> Self {
        let (catalog, inventory, orders, keys) = Self::repositories(services);
        Self {
            catalog: CatalogService::new(catalog),
            inventory: InventoryService::new(inventory),
            orders,
            keys,
            cache: services.cache.clone(),
            payments: PaymentRegistry::from_env(),
            currency: settings.currency.clone(),
        }
    }

    #[allow(clippy::type_complexity)]
    fn repositories(
        services: &Services,
    ) -> (Arc<dyn CatalogRepository>, Arc<dyn InventoryRepository>, Arc<dyn OrderRepository>, Arc<dyn ApiKeyRepository>)
    {
        match &services.db {
            #[cfg(feature = "sql")]
            Database::Sql(db) => (
                Arc::new(catalog::infrastructure::sql::SqlCatalogRepository::new(db.clone())),
                Arc::new(inventory::infrastructure::sql::SqlInventoryRepository::new(db.clone())),
                Arc::new(orders::infrastructure::sql::SqlOrderRepository::new(db.clone())),
                Arc::new(exchange::infrastructure::sql::SqlApiKeyRepository::new(db.clone())),
            ),
            #[cfg(feature = "mongodb")]
            Database::Mongo(db) => (
                Arc::new(catalog::infrastructure::mongo::MongoCatalogRepository::new(db)),
                Arc::new(inventory::infrastructure::mongo::MongoInventoryRepository::new(db)),
                Arc::new(orders::infrastructure::mongo::MongoOrderRepository::new(db)),
                Arc::new(exchange::infrastructure::mongo::MongoApiKeyRepository::new(db)),
            ),
        }
    }

    pub fn install(self, app: App) -> App {
        let carts = CartService::new(
            Arc::new(CacheCartStore::new(self.cache.clone())),
            self.catalog.clone(),
            self.inventory.clone(),
        );
        let orders = OrderService::new(self.orders.clone(), self.inventory.clone(), self.payments.clone());
        let checkout = CheckoutService::new(self.orders, self.inventory.clone(), self.payments.clone(), self.currency);
        app.state(ImportService::new(self.catalog.clone(), self.inventory.clone()))
            .state(ApiKeyService::new(self.keys, self.cache))
            .state(carts)
            .state(orders)
            .state(checkout)
            .state(self.payments)
            .state(self.catalog)
            .state(self.inventory)
    }
}

#[cfg(feature = "mongodb")]
pub async fn ensure_indexes(db: &mongodb::Database) -> voltrs::Result<()> {
    catalog::infrastructure::mongo::MongoCatalogRepository::new(db).ensure_indexes().await?;
    inventory::infrastructure::mongo::MongoInventoryRepository::new(db).ensure_indexes().await?;
    orders::infrastructure::mongo::MongoOrderRepository::new(db).ensure_indexes().await?;
    exchange::infrastructure::mongo::MongoApiKeyRepository::new(db).ensure_indexes().await
}
