//! Storage of the teams module.

#[cfg(feature = "mongodb")]
mod mongo;
#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::db::Database;
use crate::modules::teams::domain::TeamRepository;

#[cfg(feature = "mongodb")]
pub use mongo::ensure_indexes;
#[cfg(feature = "sql")]
pub use sql::migrations;

pub fn repository(db: &Database) -> Arc<dyn TeamRepository> {
    match db {
        #[cfg(feature = "sql")]
        Database::Sql(connection) => Arc::new(sql::SqlTeams::new(connection.clone())),
        #[cfg(feature = "mongodb")]
        Database::Mongo(db) => Arc::new(mongo::MongoTeams::new(db)),
    }
}
