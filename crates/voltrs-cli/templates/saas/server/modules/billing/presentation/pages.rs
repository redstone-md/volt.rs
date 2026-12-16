use voltrs::prelude::*;

use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_user, resolve, signed_in};
use crate::modules::billing::application::BillingService;
use crate::modules::billing::plans::{Plan, PlanView};
use crate::modules::teams::Teams;
use crate::modules::teams::domain::{MemberRole, Team};

#[model]
struct PricingPage {
    plans: Vec<PlanView>,
    signed_in: bool,
}

#[model]
struct BillingPage {
    viewer: User,
    team: Team,
    role: MemberRole,
    plan: PlanView,
    plans: Vec<PlanView>,
    seats_used: u32,
    stripe_enabled: bool,
    /// Debug build without Stripe: plan buttons switch the plan directly.
    test_mode: bool,
}

/// The landing page shows the plans too.
#[loader("/")]
async fn home(ctx: Ctx) -> Result<PricingPage> {
    pricing(ctx).await
}

#[loader("/pricing")]
async fn pricing(ctx: Ctx) -> Result<PricingPage> {
    Ok(PricingPage { plans: Plan::all(), signed_in: resolve(&ctx).await?.is_some() })
}

#[loader("/teams/[slug]/billing", guard = signed_in)]
async fn billing(ctx: Ctx) -> Result<BillingPage> {
    let viewer = current_user(&ctx)?;
    let teams = ctx.state::<Teams>();
    let access = teams.service.access(ctx.param("slug").unwrap_or_default(), &viewer).await?;
    let members = teams.service.repository().members(&access.team.id).await?.len();
    let invitations = teams.service.repository().invitations(&access.team.id).await?.len();
    let billing = ctx.state::<BillingService>();
    Ok(BillingPage {
        plan: Plan::find(&access.team.subscription.plan).view(),
        plans: Plan::all(),
        seats_used: (members + invitations) as u32,
        stripe_enabled: billing.stripe_enabled(),
        test_mode: billing.test_mode(),
        role: access.role,
        team: access.team,
        viewer,
    })
}
