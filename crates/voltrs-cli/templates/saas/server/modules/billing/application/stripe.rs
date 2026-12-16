//! A small client for the three Stripe calls billing needs, over its REST API.

use hmac::{Hmac, Mac};
use serde::Deserialize;
use sha2::Sha256;
use voltrs::{Error, Result, StatusCode, log};

use crate::app::{ResultExt, now};

const API: &str = "https://api.stripe.com/v1";
/// Stripe's recommended limit on the age of a signed webhook, against replays.
const WEBHOOK_TOLERANCE: i64 = 300;

pub struct Stripe {
    secret_key: String,
    http: reqwest::Client,
}

#[derive(Deserialize)]
struct Session {
    url: String,
}

/// What Checkout needs for one team.
pub struct CheckoutRequest<'a> {
    pub team_id: &'a str,
    pub price_id: &'a str,
    pub customer_id: Option<&'a str>,
    pub email: &'a str,
    pub success_url: &'a str,
    pub cancel_url: &'a str,
}

impl Stripe {
    pub fn new(secret_key: String) -> Self {
        Self { secret_key, http: reqwest::Client::new() }
    }

    /// A hosted Checkout page for a subscription; the team id travels in metadata to the webhook.
    pub async fn checkout(&self, request: CheckoutRequest<'_>) -> Result<String> {
        let mut form = vec![
            ("mode", "subscription".to_owned()),
            ("line_items[0][price]", request.price_id.to_owned()),
            ("line_items[0][quantity]", "1".to_owned()),
            ("success_url", request.success_url.to_owned()),
            ("cancel_url", request.cancel_url.to_owned()),
            ("client_reference_id", request.team_id.to_owned()),
            ("subscription_data[metadata][team_id]", request.team_id.to_owned()),
            ("allow_promotion_codes", "true".to_owned()),
        ];
        match request.customer_id {
            Some(customer) => form.push(("customer", customer.to_owned())),
            None => form.push(("customer_email", request.email.to_owned())),
        }
        Ok(self.post::<Session>("/checkout/sessions", &form).await?.url)
    }

    /// The customer portal, where owners change plan, update cards and cancel.
    pub async fn portal(&self, customer_id: &str, return_url: &str) -> Result<String> {
        let form = [("customer", customer_id.to_owned()), ("return_url", return_url.to_owned())];
        Ok(self.post::<Session>("/billing_portal/sessions", &form).await?.url)
    }

    async fn post<T: for<'de> Deserialize<'de>>(&self, path: &str, form: &[(&str, String)]) -> Result<T> {
        let response = self
            .http
            .post(format!("{API}{path}"))
            .bearer_auth(&self.secret_key)
            .form(form)
            .send()
            .await
            .or_internal("cannot reach Stripe")?;
        if !response.status().is_success() {
            let body = response.text().await.unwrap_or_default();
            log::error(&format!("Stripe answered {path} with {body}"));
            return Err(Error::new(StatusCode::BAD_GATEWAY, "Stripe refused the request; see the server log").public());
        }
        response.json().await.or_internal("cannot read Stripe's answer")
    }
}

/// Checks the `Stripe-Signature` header of a webhook: an HMAC-SHA256 of `timestamp.body` under the endpoint secret.
pub fn verify_signature(secret: &str, header: &str, body: &[u8]) -> Result<()> {
    let invalid = || Error::bad_request("invalid Stripe signature");
    let mut timestamp = None;
    let mut signatures = Vec::new();
    for part in header.split(',') {
        match part.trim().split_once('=') {
            Some(("t", value)) => timestamp = value.parse::<i64>().ok(),
            Some(("v1", value)) => signatures.extend(hex::decode(value).ok()),
            _ => {}
        }
    }
    let timestamp = timestamp.ok_or_else(invalid)?;
    if (now() - timestamp).abs() > WEBHOOK_TOLERANCE {
        return Err(invalid());
    }
    let signed = |signature: &[u8]| {
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key length");
        mac.update(timestamp.to_string().as_bytes());
        mac.update(b".");
        mac.update(body);
        // verify_slice compares in constant time.
        mac.verify_slice(signature).is_ok()
    };
    if signatures.iter().any(|signature| signed(signature)) { Ok(()) } else { Err(invalid()) }
}
