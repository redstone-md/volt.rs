use async_trait::async_trait;
use voltrs::HeaderMap;
use voltrs::prelude::*;

use crate::modules::store::payments::{PaymentEvent, PaymentProvider, PaymentRequest, PaymentStart};
use crate::modules::store::shared::Money;

/// Cash or card on delivery: nothing is charged online, the admin marks the order paid on delivery.
pub struct CashOnDelivery;

#[async_trait]
impl PaymentProvider for CashOnDelivery {
    fn id(&self) -> &'static str {
        "cod"
    }

    fn label(&self) -> &'static str {
        "Cash on delivery"
    }

    fn online(&self) -> bool {
        false
    }

    async fn start(&self, request: &PaymentRequest) -> Result<PaymentStart> {
        Ok(PaymentStart { reference: format!("cod-{}", request.order_number), redirect_url: None })
    }

    async fn webhook(&self, _: &HeaderMap, _: &[u8]) -> Result<Option<PaymentEvent>> {
        Err(not_found())
    }

    async fn refund(&self, _: &str, _: Money, _: &str) -> Result<()> {
        Ok(())
    }
}
