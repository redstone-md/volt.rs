//! The admin area: user counts, the user list with search, role changes and removal.

use voltrs::prelude::*;

use super::guards::{admin, current_user, signed_in};
use crate::app::Services;
use crate::auth::Auth;
use crate::auth::domain::{Role, User};

const PER_PAGE: u64 = 20;

#[model]
struct AdminOverview {
    viewer: User,
    users: u64,
    database: String,
    cache: String,
    mail: String,
}

#[model]
struct AdminUsers {
    viewer: User,
    users: Vec<User>,
    total: u64,
    page: u64,
    pages: u64,
    query: String,
}

#[model]
#[derive(Default)]
struct UserFilter {
    q: Option<String>,
    page: Option<u64>,
}

#[model]
pub struct SetRole {
    pub id: String,
    pub role: Role,
}

#[model]
pub struct DeleteUser {
    pub id: String,
}

#[loader("/admin", guard = signed_in, guard = admin)]
async fn overview(ctx: Ctx) -> Result<AdminOverview> {
    let services = ctx.state::<Services>();
    Ok(AdminOverview {
        viewer: current_user(&ctx)?,
        users: ctx.state::<Auth>().accounts.count().await?,
        database: services.db.kind().into(),
        cache: services.cache.kind().into(),
        mail: services.mailer.kind().into(),
    })
}

#[loader("/admin/users", guard = signed_in, guard = admin)]
async fn users(ctx: Ctx) -> Result<AdminUsers> {
    let filter: UserFilter = ctx.query().unwrap_or_default();
    let query = filter.q.unwrap_or_default();
    let page = filter.page.unwrap_or(1).max(1);
    let result = ctx.state::<Auth>().accounts.list(&query, page, PER_PAGE).await?;
    Ok(AdminUsers {
        viewer: current_user(&ctx)?,
        pages: result.total.div_ceil(PER_PAGE).max(1),
        users: result.users,
        total: result.total,
        page,
        query,
    })
}

#[action(guard = signed_in, guard = admin)]
async fn set_user_role(ctx: Ctx, input: SetRole) -> Result<()> {
    ctx.state::<Auth>().accounts.set_role(&current_user(&ctx)?, &input.id, input.role).await?;
    ctx.revalidate_prefix("/admin");
    Ok(())
}

#[action(guard = signed_in, guard = admin)]
async fn delete_user(ctx: Ctx, input: DeleteUser) -> Result<()> {
    if current_user(&ctx)?.id == input.id {
        return Err(Error::bad_request("delete your own account from the settings page"));
    }
    ctx.state::<Auth>().accounts.delete(&input.id).await?;
    ctx.revalidate_prefix("/admin");
    Ok(())
}
