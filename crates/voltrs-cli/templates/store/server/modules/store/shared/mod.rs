//! Value objects and helpers used by several store domains.

mod money;
#[cfg(feature = "mongodb")]
mod mongo;
mod page;
#[cfg(feature = "sql")]
mod schema;
mod settings;
mod slug;
#[cfg(feature = "sql")]
mod sql;
mod viewer;

pub use money::Money;
#[cfg(feature = "mongodb")]
pub use mongo::{contains, ensure_index, mongo_error};
pub use page::{Page, PageQuery};
#[cfg(feature = "sql")]
pub use schema::EntityTables;
pub use settings::StoreSettings;
pub use slug::slugify;
#[cfg(feature = "sql")]
pub use sql::db_error;
pub use viewer::{WithViewer, visitor};

/// A new time-ordered id, so ids sort by creation in every database.
pub fn new_id() -> String {
    uuid::Uuid::now_v7().simple().to_string()
}

pub use crate::app::now;
