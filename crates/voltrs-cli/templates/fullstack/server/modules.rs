//! The feature modules of this app. Templates built on this one replace this file to add theirs.

use crate::app::Module;

/// Every module, in the order their migrations and start hooks run.
pub fn modules() -> Vec<Box<dyn Module>> {
    vec![Box::new(crate::auth::AuthModule)]
}
