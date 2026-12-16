use async_trait::async_trait;
use voltrs::HeaderMap;
use voltrs::prelude::*;

use crate::modules::store::shared::Money;

/// What a provider needs to take a payment for an order.
#[derive(Clone, Debug)]
pub struct PaymentRequest {
    pub order_id: String,
    pub order_number: String,
    pub amount: Money,
    /// ISO 4217, upper case.
    pub currency: String,
    pub email: String,
    /// Absolute URL the customer returns to after paying.
    pub return_url: String,
}

/// How checkout continues: to the provider's page, or straight to the order when nothing is paid online.
#[derive(Clone, Debug)]
pub struct PaymentStart {
    /// The provider's id of this payment, used to match webhooks.
    pub reference: String,
    pub redirect_url: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaymentOutcome {
    Succeeded,
    Failed,
    Refunded,
}

/// A verified notification from a provider.
#[derive(Clone, Debug)]
pub struct PaymentEvent {
    pub reference: String,
    pub outcome: PaymentOutcome,
    pub amount: Money,
}

/// One payment provider. Implementations verify webhooks themselves, so an event that reaches the order domain is
/// genuine.
#[async_trait]
pub trait PaymentProvider: Send + Sync {
    /// Stable id used in URLs and stored on orders.
    fn id(&self) -> &'static str;
    /// Name shown at checkout.
    fn label(&self) -> &'static str;
    /// False when nothing is paid online (cash on delivery): the order waits for the admin to mark it paid.
    fn online(&self) -> bool {
        true
    }
    async fn start(&self, request: &PaymentRequest) -> Result<PaymentStart>;
    /// Parses and verifies a webhook. `Ok(None)` acknowledges events the store does not act on.
    async fn webhook(&self, headers: &HeaderMap, body: &[u8]) -> Result<Option<PaymentEvent>>;
    async fn refund(&self, reference: &str, amount: Money, currency: &str) -> Result<()>;
}
