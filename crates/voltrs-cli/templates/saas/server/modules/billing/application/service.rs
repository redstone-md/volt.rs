use std::sync::Arc;

use voltrs::{Error, Result};

use super::stripe::{CheckoutRequest, Stripe};
use crate::auth::domain::User;
use crate::modules::billing::plans::{FREE, Interval, Plan};
use crate::modules::teams::application::TeamAccess;
use crate::modules::teams::domain::{MemberRole, Subscription, TeamRepository};

/// Where the browser goes after a billing action: a Stripe page, or back to the billing page.
pub enum Destination {
    External(String),
    Reload,
}

/// Plan changes for teams. With `STRIPE_SECRET_KEY` unset, debug builds switch plans directly so the
/// whole app can be tried without a Stripe account; release builds refuse instead.
pub struct BillingService {
    pub(super) teams: Arc<dyn TeamRepository>,
    stripe: Option<Stripe>,
    pub(super) webhook_secret: Option<String>,
    app_url: String,
}

impl BillingService {
    pub fn new(teams: Arc<dyn TeamRepository>, app_url: String) -> Self {
        Self {
            teams,
            stripe: env("STRIPE_SECRET_KEY").map(Stripe::new),
            webhook_secret: env("STRIPE_WEBHOOK_SECRET"),
            app_url,
        }
    }

    pub fn stripe_enabled(&self) -> bool {
        self.stripe.is_some()
    }

    /// Plans can be switched without Stripe: only in debug builds without a key.
    pub fn test_mode(&self) -> bool {
        self.stripe.is_none() && cfg!(debug_assertions)
    }

    /// Starts Checkout for a paid plan, or sends a subscribed team to the portal, where Stripe handles
    /// upgrades, downgrades and proration.
    pub async fn change_plan(
        &self,
        access: &TeamAccess,
        user: &User,
        plan: &str,
        interval: Interval,
    ) -> Result<Destination> {
        access.require(MemberRole::Owner)?;
        if !Plan::exists(plan) {
            return Err(Error::bad_request("unknown plan"));
        }
        let subscription = &access.team.subscription;
        let Some(stripe) = &self.stripe else {
            return self.switch_without_stripe(access, plan).await;
        };
        if let (Some(customer), Some(_)) = (&subscription.customer_id, &subscription.subscription_id) {
            return Ok(Destination::External(stripe.portal(customer, &self.billing_url(access)).await?));
        }
        if plan == FREE {
            return Ok(Destination::Reload);
        }
        let price_id = Plan::find(plan).price_id(interval).ok_or_else(|| {
            Error::bad_request(format!("set STRIPE_PRICE_{}_* to sell this plan", plan.to_uppercase()))
        })?;
        let billing_url = self.billing_url(access);
        let url = stripe
            .checkout(CheckoutRequest {
                team_id: &access.team.id,
                price_id: &price_id,
                customer_id: subscription.customer_id.as_deref(),
                email: &user.email,
                success_url: &format!("{billing_url}?checkout=success"),
                cancel_url: &billing_url,
            })
            .await?;
        Ok(Destination::External(url))
    }

    /// The Stripe customer portal: invoices, payment methods and cancellation.
    pub async fn portal(&self, access: &TeamAccess) -> Result<Destination> {
        access.require(MemberRole::Owner)?;
        let stripe = self.stripe.as_ref().ok_or_else(not_configured)?;
        let customer = access
            .team
            .subscription
            .customer_id
            .as_deref()
            .ok_or_else(|| Error::bad_request("this team has no subscription yet"))?;
        Ok(Destination::External(stripe.portal(customer, &self.billing_url(access)).await?))
    }

    async fn switch_without_stripe(&self, access: &TeamAccess, plan: &str) -> Result<Destination> {
        if !self.test_mode() {
            return Err(not_configured());
        }
        let status = if plan == FREE { "" } else { "active" };
        let subscription = Subscription { plan: plan.into(), status: status.into(), ..Subscription::default() };
        self.teams.set_subscription(&access.team.id, &subscription).await?;
        Ok(Destination::Reload)
    }

    fn billing_url(&self, access: &TeamAccess) -> String {
        format!("{}/teams/{}/billing", self.app_url, access.team.slug)
    }
}

fn not_configured() -> Error {
    Error::bad_request("Billing is not set up: add STRIPE_SECRET_KEY to the environment")
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.trim().is_empty())
}
