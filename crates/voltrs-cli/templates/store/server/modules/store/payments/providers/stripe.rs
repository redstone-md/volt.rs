use async_trait::async_trait;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use voltrs::HeaderMap;
use voltrs::prelude::*;

use super::http::{client, provider_error, send_json};
use crate::modules::store::payments::{PaymentEvent, PaymentOutcome, PaymentProvider, PaymentRequest, PaymentStart};
use crate::modules::store::shared::{Money, now};

const API: &str = "https://api.stripe.com/v1";
/// Webhooks signed longer ago than this are refused, so a captured request cannot be replayed later.
const SIGNATURE_TOLERANCE_SECS: i64 = 300;

/// Stripe Checkout: the customer pays on Stripe's page; `checkout.session.*` webhooks settle the order.
pub struct Stripe {
    secret_key: String,
    webhook_secret: String,
}

impl Stripe {
    pub fn from_env() -> Option<Self> {
        let secret_key = std::env::var("STRIPE_SECRET_KEY").ok().filter(|k| !k.is_empty())?;
        let webhook_secret = std::env::var("STRIPE_WEBHOOK_SECRET").ok().filter(|k| !k.is_empty())?;
        Some(Self { secret_key, webhook_secret })
    }

    /// Checks the `Stripe-Signature` header: `t=<unix>,v1=<hex hmac of "t.body">`.
    fn verify(&self, header: &str, body: &[u8]) -> Result<()> {
        let mut timestamp = None;
        let mut signatures = Vec::new();
        for part in header.split(',') {
            match part.split_once('=') {
                Some(("t", value)) => timestamp = value.parse::<i64>().ok(),
                Some(("v1", value)) => signatures.extend(hex::decode(value).ok()),
                _ => {}
            }
        }
        let timestamp = timestamp.ok_or_else(|| Error::bad_request("bad signature"))?;
        if (now() - timestamp).abs() > SIGNATURE_TOLERANCE_SECS {
            return Err(Error::bad_request("signature expired"));
        }
        let valid = signatures.iter().any(|signature| {
            let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(self.webhook_secret.as_bytes()) else { return false };
            mac.update(timestamp.to_string().as_bytes());
            mac.update(b".");
            mac.update(body);
            mac.verify_slice(signature).is_ok()
        });
        if valid { Ok(()) } else { Err(Error::bad_request("bad signature")) }
    }
}

#[async_trait]
impl PaymentProvider for Stripe {
    fn id(&self) -> &'static str {
        "stripe"
    }

    fn label(&self) -> &'static str {
        "Card (Stripe)"
    }

    async fn start(&self, request: &PaymentRequest) -> Result<PaymentStart> {
        let amount = request.amount.minor.to_string();
        let currency = request.currency.to_lowercase();
        let name = format!("Order {}", request.order_number);
        let form = [
            ("mode", "payment"),
            ("success_url", request.return_url.as_str()),
            ("cancel_url", request.return_url.as_str()),
            ("customer_email", request.email.as_str()),
            ("client_reference_id", request.order_id.as_str()),
            ("line_items[0][quantity]", "1"),
            ("line_items[0][price_data][currency]", currency.as_str()),
            ("line_items[0][price_data][unit_amount]", amount.as_str()),
            ("line_items[0][price_data][product_data][name]", name.as_str()),
        ];
        let request = client().post(format!("{API}/checkout/sessions")).bearer_auth(&self.secret_key).form(&form);
        let session = send_json("stripe", request).await?;
        let reference = session["id"].as_str().ok_or_else(|| provider_error("stripe", "session without id"))?;
        Ok(PaymentStart { reference: reference.into(), redirect_url: session["url"].as_str().map(str::to_owned) })
    }

    async fn webhook(&self, headers: &HeaderMap, body: &[u8]) -> Result<Option<PaymentEvent>> {
        let header = headers.get("stripe-signature").and_then(|v| v.to_str().ok()).unwrap_or_default();
        self.verify(header, body)?;
        let event: Value = serde_json::from_slice(body).map_err(|_| Error::bad_request("bad payload"))?;
        let session = &event["data"]["object"];
        let outcome = match (event["type"].as_str(), session["payment_status"].as_str()) {
            (Some("checkout.session.completed"), Some("paid")) => PaymentOutcome::Succeeded,
            (Some("checkout.session.async_payment_succeeded"), _) => PaymentOutcome::Succeeded,
            (Some("checkout.session.async_payment_failed" | "checkout.session.expired"), _) => PaymentOutcome::Failed,
            _ => return Ok(None),
        };
        let reference = session["id"].as_str().ok_or_else(|| Error::bad_request("bad payload"))?;
        let amount = Money::new(session["amount_total"].as_i64().unwrap_or_default());
        Ok(Some(PaymentEvent { reference: reference.into(), outcome, amount }))
    }

    async fn refund(&self, reference: &str, amount: Money, _: &str) -> Result<()> {
        let session_url = format!("{API}/checkout/sessions/{reference}");
        let session = send_json("stripe", client().get(session_url).bearer_auth(&self.secret_key)).await?;
        let intent = session["payment_intent"].as_str().ok_or_else(|| provider_error("stripe", "no payment intent"))?;
        let form = [("payment_intent", intent.to_owned()), ("amount", amount.minor.to_string())];
        send_json("stripe", client().post(format!("{API}/refunds")).bearer_auth(&self.secret_key).form(&form)).await?;
        Ok(())
    }
}
