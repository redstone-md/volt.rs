use std::sync::Arc;

use voltrs::prelude::*;

use super::PaymentProvider;
use super::providers::{CashOnDelivery, Stripe, YooKassa};

/// A payment method offered at checkout.
#[model]
#[derive(Clone, Debug)]
pub struct PaymentMethod {
    pub id: String,
    pub label: String,
    pub online: bool,
}

/// The providers turned on by the environment, in checkout order.
#[derive(Clone)]
pub struct PaymentRegistry {
    providers: Vec<Arc<dyn PaymentProvider>>,
}

impl PaymentRegistry {
    pub fn new(providers: Vec<Arc<dyn PaymentProvider>>) -> Self {
        Self { providers }
    }

    /// Stripe with `STRIPE_SECRET_KEY` and `STRIPE_WEBHOOK_SECRET`, YooKassa with `YOOKASSA_SHOP_ID` and
    /// `YOOKASSA_SECRET_KEY`, cash on delivery unless `PAYMENTS_COD=false`.
    pub fn from_env() -> Self {
        let mut providers: Vec<Arc<dyn PaymentProvider>> = Vec::new();
        if let Some(stripe) = Stripe::from_env() {
            providers.push(Arc::new(stripe));
        }
        if let Some(yookassa) = YooKassa::from_env() {
            providers.push(Arc::new(yookassa));
        }
        if std::env::var("PAYMENTS_COD").map(|v| v != "false").unwrap_or(true) {
            providers.push(Arc::new(CashOnDelivery));
        }
        Self::new(providers)
    }

    pub fn get(&self, id: &str) -> Result<Arc<dyn PaymentProvider>> {
        self.providers
            .iter()
            .find(|p| p.id() == id)
            .cloned()
            .ok_or_else(|| Error::bad_request("unknown payment method"))
    }

    pub fn methods(&self) -> Vec<PaymentMethod> {
        self.providers
            .iter()
            .map(|p| PaymentMethod { id: p.id().into(), label: p.label().into(), online: p.online() })
            .collect()
    }
}
