//! Application wiring: the module contract, shared services and the start sequence.

mod bootstrap;
mod errors;
mod module;

pub use bootstrap::Bootstrap;
pub use errors::{ResultExt, now};
pub use module::{Module, Services};
