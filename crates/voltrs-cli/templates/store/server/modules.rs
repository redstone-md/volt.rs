//! The feature modules of this app: accounts from the `fullstack` template, and the store.

pub mod store;

use crate::app::Module;

/// Every module, in the order their migrations and start hooks run.
pub fn modules() -> Vec<Box<dyn Module>> {
    vec![Box::new(crate::auth::AuthModule), Box::new(store::StoreModule)]
}
