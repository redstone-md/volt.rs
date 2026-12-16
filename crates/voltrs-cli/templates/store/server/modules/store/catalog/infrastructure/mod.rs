//! Storage of the catalog: SeaORM tables for SQLite, PostgreSQL and MySQL, and MongoDB collections.

#[cfg(feature = "mongodb")]
pub mod mongo;
#[cfg(feature = "sql")]
pub mod sql;
