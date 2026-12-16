//! Storage of warehouses, stock levels and the ledger, in SQL databases and MongoDB.

#[cfg(feature = "mongodb")]
pub mod mongo;
#[cfg(feature = "sql")]
pub mod sql;
