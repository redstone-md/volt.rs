//! Auth repositories on SQLite, PostgreSQL and MySQL.

mod entities;
mod migration;
mod records;
mod users;

pub use records::{SqlAccounts, SqlSessions, SqlTokens};
pub use users::SqlUsers;

/// The auth module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreateAuthTables)]
}
