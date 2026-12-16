use voltrs::prelude::*;
use voltrs::serde_json;

use crate::modules::billing::application::BillingService;

/// Point a Stripe webhook endpoint here with the `checkout.session.completed` and
/// `customer.subscription.*` events, and put its signing secret in `STRIPE_WEBHOOK_SECRET`.
#[post("/api/stripe/webhook")]
async fn stripe_webhook(ctx: Ctx) -> Result<Response> {
    ctx.state::<BillingService>().handle_webhook(ctx.header("stripe-signature"), ctx.body()).await?;
    Ok(Response::json(&serde_json::json!({ "received": true })))
}
