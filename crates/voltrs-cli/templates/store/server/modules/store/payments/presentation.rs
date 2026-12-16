use voltrs::prelude::*;

use super::PaymentRegistry;
use crate::modules::store::orders::OrderService;

/// One endpoint for every provider's notifications. Providers verify the request; a bad signature answers 400 and
/// the provider retries later.
#[post("/api/payments/webhook/[provider]")]
async fn payment_webhook(ctx: Ctx) -> Result<StatusCode> {
    let id = ctx.param("provider").unwrap_or_default().to_owned();
    let provider = ctx.state::<PaymentRegistry>().get(&id).map_err(|_| not_found())?;
    if let Some(event) = provider.webhook(ctx.headers(), ctx.body()).await? {
        ctx.state::<OrderService>().apply_payment(&id, event).await?;
    }
    Ok(StatusCode::OK)
}
