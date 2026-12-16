use voltrs::prelude::*;

use super::sessions::{SESSION_COOKIE, Session, SessionStore};
use super::users::{User, UserStore};

/// Lets the request through with a live session and hands the user and session to the handler.
pub async fn signed_in(ctx: &Ctx) -> Result<()> {
    let session = match ctx.private_cookie(SESSION_COOKIE) {
        Some(id) => ctx.state::<SessionStore>().get(&id)?,
        None => None,
    };
    let session = session.ok_or_else(|| Error::unauthorized("sign in to continue"))?;
    let user = ctx.state::<UserStore>().find(session.user_id)?.ok_or_else(|| Error::unauthorized("account removed"))?;
    ctx.insert_extension(user);
    ctx.insert_extension(session);
    Ok(())
}

/// Runs after `signed_in`: only admins pass.
pub async fn admin(ctx: &Ctx) -> Result<()> {
    if ctx.require_extension::<User>()?.admin { Ok(()) } else { Err(Error::forbidden("admins only")) }
}

/// The session of the current request, set by `signed_in`.
pub fn current(ctx: &Ctx) -> Result<(User, Session)> {
    Ok((ctx.require_extension()?, ctx.require_extension()?))
}
