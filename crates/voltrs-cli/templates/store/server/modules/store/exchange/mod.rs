//! The exchange protocol: outside systems (an ERP, 1C, a supplier feed, a script) fill the catalog, prices and
//! stock, and pick up orders. Two adapters share one set of import use cases: a JSON API and CommerceML 2.

pub mod application;
pub mod domain;
pub mod infrastructure;
mod presentation;

pub use application::{ApiKeyService, ImportService};
pub use domain::ApiKeyRepository;
