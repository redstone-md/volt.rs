//! Billing: plans, Stripe Checkout and the customer portal, with webhooks that keep each team's plan current.

pub mod application;
pub mod plans;
mod presentation;

use voltrs::App;

use crate::app::{Module, Services};
use application::BillingService;

pub struct BillingModule;

impl Module for BillingModule {
    fn name(&self) -> &'static str {
        "billing"
    }

    fn register(&self, app: App, services: &Services) -> App {
        let teams = crate::modules::teams::repository(&services.db);
        app.state(BillingService::new(teams, services.config.app_url.clone()))
    }
}
