//! Pages behind sign-in: the user's dashboard and the admin list of accounts.

use voltrs::prelude::*;

use crate::auth::guards::{admin, current, signed_in};
use crate::auth::sessions::{Session, SessionStore};
use crate::auth::users::{User, UserStore};

#[model]
struct Dashboard {
    user: User,
    current_session: String,
    sessions: Vec<Session>,
}

#[model]
struct AdminPage {
    users: Vec<User>,
}

#[loader("/dashboard", guard = signed_in)]
async fn dashboard(ctx: Ctx) -> Result<Dashboard> {
    let (user, session) = current(&ctx)?;
    let sessions = ctx.state::<SessionStore>().for_user(user.id)?;
    Ok(Dashboard { user, current_session: session.id, sessions })
}

#[loader("/admin", guard = signed_in, guard = admin)]
async fn admin_page(ctx: Ctx) -> Result<AdminPage> {
    Ok(AdminPage { users: ctx.state::<UserStore>().all()? })
}
