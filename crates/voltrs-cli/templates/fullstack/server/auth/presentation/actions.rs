//! Sign-up, sign-in, sign-out and the email links.

use voltrs::prelude::*;

use super::cookie::{SessionCookie, local_path};
use super::guards::{current_session, current_user, signed_in};
use super::limits::RateLimit;
use crate::auth::Auth;
use crate::auth::domain::User;

#[model]
pub struct SignUp {
    pub name: String,
    pub email: String,
    pub password: String,
    /// Local path to open after signing in.
    pub next: Option<String>,
}

#[model]
pub struct SignIn {
    pub email: String,
    pub password: String,
    pub next: Option<String>,
}

#[model]
pub struct ForgotPassword {
    pub email: String,
}

#[model]
pub struct ResetPassword {
    pub token: String,
    pub password: String,
}

/// What a form shows after an action that does not redirect.
#[model]
pub struct Notice {
    pub message: String,
}

#[action]
async fn sign_up(ctx: Ctx, input: SignUp) -> Result<()> {
    RateLimit::SIGN_UP.check(&ctx).await?;
    let user = ctx.state::<Auth>().accounts.register(&input.name, &input.email, input.password).await?;
    start_session(&ctx, &user, input.next.as_deref()).await
}

#[action]
async fn sign_in(ctx: Ctx, input: SignIn) -> Result<()> {
    RateLimit::SIGN_IN.check(&ctx).await?;
    let user = ctx.state::<Auth>().accounts.authenticate(&input.email, input.password).await?;
    let user = user.ok_or_else(|| Error::validation([("password", "Wrong email or password")]))?;
    start_session(&ctx, &user, input.next.as_deref()).await
}

#[action(guard = signed_in)]
async fn sign_out(ctx: Ctx) -> Result<()> {
    let (user, session) = (current_user(&ctx)?, current_session(&ctx)?);
    ctx.state::<Auth>().sessions.revoke(&user, &session.id).await?;
    SessionCookie::clear(&ctx);
    Err(redirect("/"))
}

#[action]
async fn forgot_password(ctx: Ctx, input: ForgotPassword) -> Result<Notice> {
    RateLimit::EMAIL.check(&ctx).await?;
    ctx.state::<Auth>().recovery.request_reset(&input.email).await?;
    Ok(Notice { message: "If an account uses this address, a reset link is on its way.".into() })
}

#[action]
async fn reset_password(ctx: Ctx, input: ResetPassword) -> Result<()> {
    RateLimit::EMAIL.check(&ctx).await?;
    let user = ctx.state::<Auth>().recovery.reset_password(&input.token, input.password).await?;
    start_session(&ctx, &user, Some("/dashboard")).await
}

#[action(guard = signed_in)]
async fn resend_verification(ctx: Ctx) -> Result<Notice> {
    RateLimit::EMAIL.check(&ctx).await?;
    let user = current_user(&ctx)?;
    if user.email_verified {
        return Ok(Notice { message: "Your email is already confirmed.".into() });
    }
    ctx.state::<Auth>().recovery.send_verification(&user).await?;
    Ok(Notice { message: format!("We sent a new link to {}.", user.email) })
}

/// Sets the session cookie and redirects, the way Next.js `redirect()` ends an action.
pub async fn start_session(ctx: &Ctx, user: &User, next: Option<&str>) -> Result<()> {
    let secret = ctx.state::<Auth>().sessions.start(user, ctx.header("user-agent").unwrap_or("unknown")).await?;
    SessionCookie::set(ctx, secret)?;
    Err(redirect(local_path(next, "/dashboard")))
}
