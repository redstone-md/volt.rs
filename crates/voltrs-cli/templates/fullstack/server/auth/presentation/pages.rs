//! Loaders of the sign-in pages and the dashboard.

use voltrs::prelude::*;

use super::actions::start_session;
use super::guards::{current_user, resolve, signed_in};
use crate::auth::Auth;
use crate::auth::domain::User;
use crate::auth::oauth::ProviderInfo;

/// The sign-in and sign-up pages: the configured OAuth providers and an error from a failed OAuth round trip.
#[model]
struct AuthPage {
    providers: Vec<ProviderInfo>,
    error: Option<String>,
}

#[model]
struct DashboardPage {
    viewer: User,
    sessions: u32,
    linked_accounts: u32,
    member_days: i64,
}

/// A page opened from an emailed link; the loader keeps it from being prerendered without its token.
#[model]
struct TokenPage {
    token: String,
}

#[model]
struct VerifyEmail {
    token: String,
}

#[loader("/verify-email")]
async fn verify_email_page(ctx: Ctx) -> Result<TokenPage> {
    Ok(TokenPage { token: ctx.query_param("token").unwrap_or_default() })
}

#[loader("/reset-password")]
async fn reset_password_page(ctx: Ctx) -> Result<TokenPage> {
    Ok(TokenPage { token: ctx.query_param("token").unwrap_or_default() })
}

#[loader("/sign-in")]
async fn sign_in_page(ctx: Ctx) -> Result<AuthPage> {
    auth_page(&ctx).await
}

#[loader("/sign-up")]
async fn sign_up_page(ctx: Ctx) -> Result<AuthPage> {
    auth_page(&ctx).await
}

/// Signed-in visitors skip the forms.
async fn auth_page(ctx: &Ctx) -> Result<AuthPage> {
    if resolve(ctx).await?.is_some() {
        return Err(redirect("/dashboard"));
    }
    Ok(AuthPage { providers: ctx.state::<Auth>().providers.list(), error: ctx.query_param("error") })
}

#[loader("/dashboard", guard = signed_in)]
async fn dashboard(ctx: Ctx) -> Result<DashboardPage> {
    let viewer = current_user(&ctx)?;
    let auth = ctx.state::<Auth>();
    Ok(DashboardPage {
        sessions: auth.sessions.list(&viewer).await?.len() as u32,
        linked_accounts: auth.linker.linked(&viewer).await?.len() as u32,
        member_days: (crate::app::now() - viewer.created_at) / 86_400,
        viewer,
    })
}

/// Email links only open a page with a button: mail scanners that follow links do not use up the token.
#[action]
async fn verify_email(ctx: Ctx, input: VerifyEmail) -> Result<()> {
    let user = ctx.state::<Auth>().recovery.verify_email(&input.token).await?;
    match resolve(&ctx).await? {
        Some(_) => Err(redirect("/dashboard")),
        None => start_session(&ctx, &user, Some("/dashboard")).await,
    }
}
