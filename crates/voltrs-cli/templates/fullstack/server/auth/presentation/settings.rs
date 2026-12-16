//! The account settings page: profile, password, linked providers, devices and account removal.

use voltrs::prelude::*;

use super::SessionCookie;
use super::guards::{current_session, current_user, signed_in};
use crate::auth::Auth;
use crate::auth::domain::{LinkedAccount, Session, User};
use crate::auth::oauth::ProviderInfo;

#[model]
struct SettingsPage {
    viewer: User,
    has_password: bool,
    providers: Vec<ProviderInfo>,
    linked: Vec<LinkedAccount>,
    sessions: Vec<Session>,
    current_session: String,
}

#[model]
pub struct UpdateProfile {
    pub name: String,
    pub image: Option<String>,
}

#[model]
pub struct ChangePassword {
    pub current_password: Option<String>,
    pub new_password: String,
}

#[model]
pub struct Unlink {
    pub provider: String,
}

#[model]
pub struct RevokeSession {
    pub id: String,
}

#[model]
pub struct DeleteAccount {
    /// The account email, typed again to confirm.
    pub confirm: String,
}

#[loader("/settings", guard = signed_in)]
async fn settings(ctx: Ctx) -> Result<SettingsPage> {
    let (viewer, session) = (current_user(&ctx)?, current_session(&ctx)?);
    let auth = ctx.state::<Auth>();
    Ok(SettingsPage {
        has_password: auth.accounts.has_password(&viewer).await?,
        providers: auth.providers.list(),
        linked: auth.linker.linked(&viewer).await?,
        sessions: auth.sessions.list(&viewer).await?,
        current_session: session.id,
        viewer,
    })
}

#[action(guard = signed_in)]
async fn update_profile(ctx: Ctx, input: UpdateProfile) -> Result<()> {
    let user = current_user(&ctx)?;
    ctx.state::<Auth>().accounts.update_profile(&user, &input.name, input.image.as_deref()).await?;
    ctx.revalidate_path("/settings");
    Ok(())
}

#[action(guard = signed_in)]
async fn change_password(ctx: Ctx, input: ChangePassword) -> Result<()> {
    let (user, session) = (current_user(&ctx)?, current_session(&ctx)?);
    let auth = ctx.state::<Auth>();
    auth.accounts.change_password(&user, input.current_password, input.new_password).await?;
    // Other devices may be signed in by whoever knew the old password.
    auth.sessions.revoke_others(&user, &session).await?;
    ctx.revalidate_path("/settings");
    Ok(())
}

#[action(guard = signed_in)]
async fn unlink_account(ctx: Ctx, input: Unlink) -> Result<()> {
    let user = current_user(&ctx)?;
    ctx.state::<Auth>().linker.unlink(&user, &input.provider).await?;
    ctx.revalidate_path("/settings");
    Ok(())
}

#[action(guard = signed_in)]
async fn revoke_session(ctx: Ctx, input: RevokeSession) -> Result<()> {
    let user = current_user(&ctx)?;
    ctx.state::<Auth>().sessions.revoke(&user, &input.id).await?;
    ctx.revalidate_path("/settings");
    Ok(())
}

#[action(guard = signed_in)]
async fn revoke_other_sessions(ctx: Ctx) -> Result<()> {
    let (user, session) = (current_user(&ctx)?, current_session(&ctx)?);
    ctx.state::<Auth>().sessions.revoke_others(&user, &session).await?;
    ctx.revalidate_path("/settings");
    Ok(())
}

#[action(guard = signed_in)]
async fn delete_account(ctx: Ctx, input: DeleteAccount) -> Result<()> {
    let user = current_user(&ctx)?;
    if !input.confirm.trim().eq_ignore_ascii_case(&user.email) {
        return Err(Error::validation([("confirm", "Type your email address to confirm")]));
    }
    ctx.state::<Auth>().accounts.delete(&user.id).await?;
    SessionCookie::clear(&ctx);
    Err(redirect("/"))
}
