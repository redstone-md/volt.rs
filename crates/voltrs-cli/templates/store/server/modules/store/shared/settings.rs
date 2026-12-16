use voltrs::prelude::*;

/// Store-wide settings from the environment, sent to pages that format prices.
#[model]
#[derive(Clone, Debug)]
pub struct StoreSettings {
    /// ISO 4217 code, `STORE_CURRENCY` (default `USD`).
    pub currency: String,
    /// Unpaid online orders are cancelled after this many minutes, `ORDER_PAYMENT_TIMEOUT_MINUTES` (default 30).
    pub payment_timeout_minutes: u32,
    /// Seed demo data into an empty database, `STORE_SEED` (default true).
    pub seed: bool,
}

impl StoreSettings {
    pub fn from_env() -> Self {
        let var = |name: &str| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
        Self {
            currency: var("STORE_CURRENCY").map(|c| c.trim().to_uppercase()).unwrap_or_else(|| "USD".into()),
            payment_timeout_minutes: var("ORDER_PAYMENT_TIMEOUT_MINUTES").and_then(|m| m.parse().ok()).unwrap_or(30),
            seed: var("STORE_SEED").is_none_or(|v| v != "false"),
        }
    }
}
