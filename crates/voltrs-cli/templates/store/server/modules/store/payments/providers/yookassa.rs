use async_trait::async_trait;
use voltrs::HeaderMap;
use voltrs::prelude::*;

use super::http::{client, provider_error, send_json};
use crate::modules::store::payments::{PaymentEvent, PaymentOutcome, PaymentProvider, PaymentRequest, PaymentStart};
use crate::modules::store::shared::{Money, new_id};

const API: &str = "https://api.yookassa.ru/v3";

/// YooKassa (ЮKassa) redirect payments. Its webhooks are not signed, so every notification is confirmed by
/// fetching the payment back from the API with the shop's credentials.
pub struct YooKassa {
    shop_id: String,
    secret_key: String,
}

impl YooKassa {
    pub fn from_env() -> Option<Self> {
        let shop_id = std::env::var("YOOKASSA_SHOP_ID").ok().filter(|k| !k.is_empty())?;
        let secret_key = std::env::var("YOOKASSA_SECRET_KEY").ok().filter(|k| !k.is_empty())?;
        Some(Self { shop_id, secret_key })
    }

    fn post(&self, path: &str, body: Value) -> reqwest::RequestBuilder {
        client()
            .post(format!("{API}{path}"))
            .basic_auth(&self.shop_id, Some(&self.secret_key))
            // YooKassa deduplicates retried requests by this key.
            .header("Idempotence-Key", new_id())
            .json(&body)
    }
}

/// Minor units as the decimal string YooKassa expects: 12345 becomes "123.45".
fn decimal(amount: Money) -> String {
    format!("{}.{:02}", amount.minor / 100, amount.minor % 100)
}

fn minor(value: &Value) -> Money {
    let text = value.as_str().unwrap_or("0");
    let (whole, fraction) = text.split_once('.').unwrap_or((text, "0"));
    let cents: i64 = format!("{fraction:0<2}")[..2].parse().unwrap_or(0);
    Money::new(whole.parse::<i64>().unwrap_or(0) * 100 + cents)
}

#[async_trait]
impl PaymentProvider for YooKassa {
    fn id(&self) -> &'static str {
        "yookassa"
    }

    fn label(&self) -> &'static str {
        "YooKassa"
    }

    async fn start(&self, request: &PaymentRequest) -> Result<PaymentStart> {
        let body = json!({
            "amount": { "value": decimal(request.amount), "currency": request.currency },
            "capture": true,
            "confirmation": { "type": "redirect", "return_url": request.return_url },
            "description": format!("Order {}", request.order_number),
            "metadata": { "order_id": request.order_id },
        });
        let payment = send_json("yookassa", self.post("/payments", body)).await?;
        let reference = payment["id"].as_str().ok_or_else(|| provider_error("yookassa", "payment without id"))?;
        let redirect_url = payment["confirmation"]["confirmation_url"].as_str().map(str::to_owned);
        Ok(PaymentStart { reference: reference.into(), redirect_url })
    }

    async fn webhook(&self, _: &HeaderMap, body: &[u8]) -> Result<Option<PaymentEvent>> {
        let notification: Value = serde_json::from_slice(body).map_err(|_| Error::bad_request("bad payload"))?;
        // A refund notification names its payment in `payment_id`; every other one is the payment itself.
        let object = &notification["object"];
        let id = if notification["event"].as_str().is_some_and(|event| event.starts_with("refund.")) {
            object["payment_id"].as_str()
        } else {
            object["id"].as_str()
        };
        let Some(id) = id else { return Ok(None) };
        let url = format!("{API}/payments/{id}");
        let request = client().get(url).basic_auth(&self.shop_id, Some(&self.secret_key));
        let payment = send_json("yookassa", request).await?;
        let amount = minor(&payment["amount"]["value"]);
        let outcome = match payment["status"].as_str() {
            Some("succeeded") if minor(&payment["refunded_amount"]["value"]) >= amount => PaymentOutcome::Refunded,
            Some("succeeded") => PaymentOutcome::Succeeded,
            Some("canceled") => PaymentOutcome::Failed,
            _ => return Ok(None),
        };
        Ok(Some(PaymentEvent { reference: id.into(), outcome, amount }))
    }

    async fn refund(&self, reference: &str, amount: Money, currency: &str) -> Result<()> {
        let body = json!({ "payment_id": reference, "amount": { "value": decimal(amount), "currency": currency } });
        send_json("yookassa", self.post("/refunds", body)).await?;
        Ok(())
    }
}
