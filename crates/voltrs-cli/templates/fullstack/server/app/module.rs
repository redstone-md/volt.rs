use voltrs::App;

use crate::cache::Cache;
use crate::config::Config;
use crate::db::Database;
use crate::mail::Mailer;

/// Connections and settings every module builds its repositories and services from.
#[derive(Clone)]
pub struct Services {
    pub config: Config,
    pub db: Database,
    pub cache: Cache,
    pub mailer: Mailer,
}

/// A feature of the app (accounts, billing, a catalog): its schema and the state it adds to the server.
#[async_trait::async_trait]
pub trait Module: Send + Sync {
    /// Name used in logs.
    fn name(&self) -> &'static str;

    /// SQL schema changes of this module, applied in order by `db::Migrator`.
    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        Vec::new()
    }

    /// Creates the MongoDB indexes this module relies on; runs on every start and is idempotent.
    #[cfg(feature = "mongodb")]
    async fn ensure_indexes(&self, _db: &mongodb::Database) -> voltrs::Result<()> {
        Ok(())
    }

    /// Adds the module's state, tasks and hooks to the app.
    fn register(&self, app: App, services: &Services) -> App;
}
