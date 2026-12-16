//! Payment providers behind one trait. A provider is turned on by its keys in the environment.

mod presentation;
mod provider;
pub mod providers;
mod registry;

pub use provider::{PaymentEvent, PaymentOutcome, PaymentProvider, PaymentRequest, PaymentStart};
pub use registry::{PaymentMethod, PaymentRegistry};
