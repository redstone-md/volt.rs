//! Use cases of billing: subscribing, the customer portal and Stripe webhooks.

mod service;
mod stripe;
mod webhooks;

pub use service::{BillingService, Destination};
