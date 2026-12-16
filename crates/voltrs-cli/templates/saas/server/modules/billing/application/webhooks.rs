//! Keeps team subscriptions in step with Stripe from its webhook events.

use serde::Deserialize;
use voltrs::{Error, Result, log, serde_json};

use super::BillingService;
use super::stripe::verify_signature;
use crate::app::ResultExt;
use crate::modules::billing::plans::{FREE, Plan};
use crate::modules::teams::domain::{Subscription, Team};

#[derive(Deserialize)]
struct Event {
    #[serde(rename = "type")]
    kind: String,
    data: EventData,
}

#[derive(Deserialize)]
struct EventData {
    object: serde_json::Value,
}

#[derive(Deserialize)]
struct CheckoutSession {
    client_reference_id: Option<String>,
    customer: Option<String>,
    subscription: Option<String>,
}

#[derive(Deserialize)]
struct StripeSubscription {
    id: String,
    customer: String,
    status: String,
    #[serde(default)]
    metadata: std::collections::HashMap<String, String>,
    items: Items,
    /// Older API versions put the period end here; newer ones on each item.
    current_period_end: Option<i64>,
}

#[derive(Deserialize)]
struct Items {
    data: Vec<Item>,
}

#[derive(Deserialize)]
struct Item {
    price: Price,
    current_period_end: Option<i64>,
}

#[derive(Deserialize)]
struct Price {
    id: String,
}

impl BillingService {
    /// Verifies and applies one webhook delivery. Unknown event types are accepted and ignored.
    pub async fn handle_webhook(&self, signature: Option<&str>, body: &[u8]) -> Result<()> {
        let secret =
            self.webhook_secret.as_deref().ok_or_else(|| Error::bad_request("STRIPE_WEBHOOK_SECRET is not set"))?;
        verify_signature(secret, signature.unwrap_or_default(), body)?;
        let event: Event = serde_json::from_slice(body).map_err(|_| Error::bad_request("malformed Stripe event"))?;
        match event.kind.as_str() {
            "checkout.session.completed" => self.checkout_completed(parse(event.data.object)?).await,
            "customer.subscription.created" | "customer.subscription.updated" | "customer.subscription.deleted" => {
                self.subscription_changed(parse(event.data.object)?).await
            }
            _ => Ok(()),
        }
    }

    /// Records the customer right away, so the portal works even if subscription events arrive later.
    async fn checkout_completed(&self, session: CheckoutSession) -> Result<()> {
        let Some(team) = self.team(session.client_reference_id.as_deref(), session.customer.as_deref()).await? else {
            return Ok(());
        };
        let subscription = Subscription {
            customer_id: session.customer.or(team.subscription.customer_id.clone()),
            subscription_id: session.subscription.or(team.subscription.subscription_id.clone()),
            ..team.subscription
        };
        self.teams.set_subscription(&team.id, &subscription).await
    }

    async fn subscription_changed(&self, stripe: StripeSubscription) -> Result<()> {
        let team_id = stripe.metadata.get("team_id").map(String::as_str);
        let Some(team) = self.team(team_id, Some(&stripe.customer)).await? else {
            log::warn(&format!("Stripe subscription {} matches no team", stripe.id));
            return Ok(());
        };
        let item = stripe.items.data.first();
        // Ended subscriptions fall back to the free plan; the customer stays for the next checkout.
        let live = matches!(stripe.status.as_str(), "active" | "trialing" | "past_due");
        let plan = match item.and_then(|item| Plan::by_price(&item.price.id)) {
            Some(plan) if live => plan.id,
            _ => FREE,
        };
        let subscription = Subscription {
            plan: plan.into(),
            status: stripe.status,
            customer_id: Some(stripe.customer),
            subscription_id: live.then_some(stripe.id),
            current_period_end: item.and_then(|item| item.current_period_end).or(stripe.current_period_end),
        };
        self.teams.set_subscription(&team.id, &subscription).await
    }

    async fn team(&self, team_id: Option<&str>, customer: Option<&str>) -> Result<Option<Team>> {
        if let Some(id) = team_id
            && let Some(team) = self.teams.teams(&[id.to_owned()]).await?.into_iter().next()
        {
            return Ok(Some(team));
        }
        match customer {
            Some(customer) => self.teams.by_customer(customer).await,
            None => Ok(None),
        }
    }
}

fn parse<T: for<'de> Deserialize<'de>>(object: serde_json::Value) -> Result<T> {
    serde_json::from_value(object).or_internal("unexpected Stripe event payload")
}
