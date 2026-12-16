//! The database connection, chosen at start from the scheme of DATABASE_URL.

#[cfg(feature = "sql")]
mod migrator;
#[cfg(feature = "sql")]
pub mod schema;

use voltrs::{Error, Result};

use crate::app::{Module, ResultExt};

#[cfg(feature = "sql")]
pub use migrator::Migrator;

/// A connection pool to one database. Repositories match on it to pick their implementation.
#[derive(Clone)]
pub enum Database {
    /// SQLite, PostgreSQL or MySQL through SeaORM.
    #[cfg(feature = "sql")]
    Sql(sea_orm::DatabaseConnection),
    #[cfg(feature = "mongodb")]
    Mongo(mongodb::Database),
}

impl Database {
    /// Opens the pool for `url`: `sqlite:`, `postgres:`, `mysql:` or `mongodb:` / `mongodb+srv:`.
    pub async fn connect(url: &str) -> Result<Self> {
        let scheme = url.split(':').next().unwrap_or_default();
        match scheme {
            #[cfg(feature = "mongodb")]
            "mongodb" | "mongodb+srv" => Self::mongo(url).await,
            #[cfg(feature = "sql")]
            "sqlite" | "postgres" | "postgresql" | "mysql" | "mariadb" => Self::sql(url).await,
            _ => Err(Error::internal(format!(
                "DATABASE_URL uses `{scheme}:`, but this build has no driver for it; enable its cargo feature \
                 (sqlite, postgres, mysql or mongodb)"
            ))),
        }
    }

    #[cfg(feature = "sql")]
    async fn sql(url: &str) -> Result<Self> {
        let path = url.strip_prefix("sqlite://").and_then(|rest| rest.split('?').next());
        if let Some(dir) = path.and_then(|p| std::path::Path::new(p).parent()).filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).or_internal("cannot create the SQLite directory")?;
        }
        let mut options = sea_orm::ConnectOptions::new(url);
        options.max_connections(16).sqlx_logging(false);
        Ok(Self::Sql(sea_orm::Database::connect(options).await.or_internal("cannot connect to the database")?))
    }

    #[cfg(feature = "mongodb")]
    async fn mongo(url: &str) -> Result<Self> {
        let client = mongodb::Client::with_uri_str(url).await.or_internal("cannot connect to MongoDB")?;
        let db = client.default_database().unwrap_or_else(|| client.database("app"));
        db.run_command(mongodb::bson::doc! { "ping": 1 }).await.or_internal("cannot reach MongoDB")?;
        Ok(Self::Mongo(db))
    }

    /// Brings the schema up to date: SQL migrations, or MongoDB indexes.
    pub async fn prepare(&self, modules: &[Box<dyn Module>]) -> Result<()> {
        let _ = modules;
        match self {
            #[cfg(feature = "sql")]
            Self::Sql(connection) => {
                use sea_orm_migration::MigratorTrait;
                Migrator::up(connection, None).await.or_internal("migrations failed")
            }
            #[cfg(feature = "mongodb")]
            Self::Mongo(db) => {
                for module in modules {
                    module.ensure_indexes(db).await?;
                }
                Ok(())
            }
        }
    }

    /// The backend in use, for logs.
    pub fn kind(&self) -> &'static str {
        match self {
            #[cfg(feature = "sql")]
            Self::Sql(connection) => match connection.get_database_backend() {
                sea_orm::DatabaseBackend::Postgres => "postgres",
                sea_orm::DatabaseBackend::MySql => "mysql",
                _ => "sqlite",
            },
            #[cfg(feature = "mongodb")]
            Self::Mongo(_) => "mongodb",
        }
    }
}
