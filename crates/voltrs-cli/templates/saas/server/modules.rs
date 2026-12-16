//! The feature modules of this app: accounts from the fullstack template, then teams and billing.

pub mod billing;
pub mod teams;

use crate::app::Module;

/// Every module, in the order their migrations and start hooks run.
pub fn modules() -> Vec<Box<dyn Module>> {
    vec![Box::new(crate::auth::AuthModule), Box::new(teams::TeamsModule), Box::new(billing::BillingModule)]
}
