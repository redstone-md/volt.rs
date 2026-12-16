//! Guards for loaders, actions and API routes: `#[loader("/x", guard = signed_in)]`.

use voltrs::prelude::*;

use super::SessionCookie;
use crate::auth::Auth;
use crate::auth::domain::{Role, Session, User};

/// Lets the request through with a live session and attaches its user and session.
pub async fn signed_in(ctx: &Ctx) -> Result<()> {
    let (session, user) = resolve(ctx).await?.ok_or_else(|| Error::unauthorized("sign in to continue"))?;
    ctx.insert_extension(user);
    ctx.insert_extension(session);
    Ok(())
}

/// Runs after `signed_in`: only admins pass.
pub async fn admin(ctx: &Ctx) -> Result<()> {
    if current_user(ctx)?.role == Role::Admin { Ok(()) } else { Err(Error::forbidden("admins only")) }
}

/// The user of a request that passed `signed_in`.
pub fn current_user(ctx: &Ctx) -> Result<User> {
    ctx.require_extension()
}

/// The session of a request that passed `signed_in`.
pub fn current_session(ctx: &Ctx) -> Result<Session> {
    ctx.require_extension()
}

/// The session and user of a request, if its cookie names a live session; for routes open to everyone.
pub async fn resolve(ctx: &Ctx) -> Result<Option<(Session, User)>> {
    match SessionCookie::read(ctx) {
        Some(secret) => ctx.state::<Auth>().sessions.resolve(&secret).await,
        None => Ok(None),
    }
}
