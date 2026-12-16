//! The online store: catalog, warehouses and stock, carts, checkout, payments, the exchange protocol and the
//! admin panel. `StoreModule` plugs it into the app the same way the `fullstack` template's auth module does.

mod admin;
pub mod cart;
pub mod catalog;
pub mod exchange;
pub mod inventory;
pub mod orders;
pub mod payments;
mod seed;
pub mod shared;
mod wiring;

use voltrs::{App, AppHandle};

use crate::app::{Module, Services};
use orders::OrderService;
use shared::StoreSettings;

pub struct StoreModule;

#[async_trait::async_trait]
impl Module for StoreModule {
    fn name(&self) -> &'static str {
        "store"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        vec![
            Box::new(catalog::infrastructure::sql::CreateCatalog),
            Box::new(inventory::infrastructure::sql::CreateInventory),
            Box::new(orders::infrastructure::sql::CreateOrders),
            Box::new(exchange::infrastructure::sql::CreateApiKeys),
        ]
    }

    #[cfg(feature = "mongodb")]
    async fn ensure_indexes(&self, db: &mongodb::Database) -> voltrs::Result<()> {
        wiring::ensure_indexes(db).await
    }

    fn register(&self, app: App, services: &Services) -> App {
        let settings = StoreSettings::from_env();
        let app = wiring::Wiring::new(services, &settings).install(app);
        app.state(settings).on_start(seed::seed).task(expire_unpaid_orders)
    }
}

/// Cancels unpaid online orders every minute, so abandoned payments give their stock back.
async fn expire_unpaid_orders(app: AppHandle) {
    let timeout = i64::from(app.state::<StoreSettings>().payment_timeout_minutes) * 60;
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(60));
    loop {
        tokio::select! {
            _ = app.stopping() => break,
            _ = tick.tick() => {
                if let Err(error) = app.state::<OrderService>().expire_unpaid(timeout).await {
                    voltrs::log::error(&format!("expiring unpaid orders failed: {error}"));
                }
            }
        }
    }
}
