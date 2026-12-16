use voltrs::prelude::*;

use crate::auth::presentation::guards::{current_user, signed_in};
use crate::modules::billing::application::{BillingService, Destination};
use crate::modules::billing::plans::Interval;
use crate::modules::teams::Teams;

#[model]
pub struct ChangePlan {
    pub slug: String,
    pub plan: String,
    pub interval: Interval,
}

#[model]
pub struct BillingTeam {
    pub slug: String,
}

/// A Stripe page to open; `None` when the change already happened and the page was refreshed.
#[model]
pub struct BillingRedirect {
    pub url: Option<String>,
}

#[action(guard = signed_in)]
async fn change_plan(ctx: Ctx, input: ChangePlan) -> Result<BillingRedirect> {
    let user = current_user(&ctx)?;
    let access = ctx.state::<Teams>().service.access(&input.slug, &user).await?;
    let destination = ctx.state::<BillingService>().change_plan(&access, &user, &input.plan, input.interval).await?;
    Ok(follow(&ctx, destination))
}

#[action(guard = signed_in)]
async fn open_billing_portal(ctx: Ctx, input: BillingTeam) -> Result<BillingRedirect> {
    let access = ctx.state::<Teams>().service.access(&input.slug, &current_user(&ctx)?).await?;
    Ok(follow(&ctx, ctx.state::<BillingService>().portal(&access).await?))
}

/// Stripe pages live on another origin, so the client navigates there itself instead of an action redirect.
fn follow(ctx: &Ctx, destination: Destination) -> BillingRedirect {
    match destination {
        Destination::External(url) => BillingRedirect { url: Some(url) },
        Destination::Reload => {
            ctx.revalidate_prefix("/teams");
            BillingRedirect { url: None }
        }
    }
}
