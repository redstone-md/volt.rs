use voltrs::prelude::*;

use crate::auth::presentation::guards::{current_user, signed_in};
use crate::modules::teams::Teams;
use crate::modules::teams::application::TeamAccess;
use crate::modules::teams::domain::MemberRole;

#[model]
pub struct CreateTeam {
    pub name: String,
}

#[model]
pub struct RenameTeam {
    pub slug: String,
    pub name: String,
}

#[model]
pub struct TeamRef {
    pub slug: String,
}

#[model]
pub struct InviteMember {
    pub slug: String,
    pub email: String,
    pub role: MemberRole,
}

/// The link of a new invitation, shown so it can be shared by hand too.
#[model]
pub struct InvitationLink {
    pub message: String,
    pub link: String,
}

#[model]
pub struct MemberRef {
    pub slug: String,
    pub user_id: String,
}

#[model]
pub struct SetMemberRole {
    pub slug: String,
    pub user_id: String,
    pub role: MemberRole,
}

#[model]
pub struct InvitationRef {
    pub slug: String,
    pub id: String,
}

#[model]
pub struct AcceptInvitation {
    pub token: String,
}

async fn access(ctx: &Ctx, slug: &str) -> Result<TeamAccess> {
    ctx.state::<Teams>().service.access(slug, &current_user(ctx)?).await
}

#[action(guard = signed_in)]
async fn create_team(ctx: Ctx, input: CreateTeam) -> Result<()> {
    let team = ctx.state::<Teams>().service.create(&current_user(&ctx)?, &input.name).await?;
    Err(redirect(format!("/teams/{}", team.slug)))
}

#[action(guard = signed_in)]
async fn rename_team(ctx: Ctx, input: RenameTeam) -> Result<()> {
    let access = access(&ctx, &input.slug).await?;
    ctx.state::<Teams>().service.rename(&access, &input.name).await?;
    ctx.revalidate_prefix("/teams");
    Ok(())
}

#[action(guard = signed_in)]
async fn delete_team(ctx: Ctx, input: TeamRef) -> Result<()> {
    let access = access(&ctx, &input.slug).await?;
    ctx.state::<Teams>().service.delete(&access).await?;
    Err(redirect("/teams"))
}

#[action(guard = signed_in)]
async fn invite_member(ctx: Ctx, input: InviteMember) -> Result<InvitationLink> {
    crate::auth::presentation::limits::RateLimit::EMAIL.check(&ctx).await?;
    let access = access(&ctx, &input.slug).await?;
    let inviter = current_user(&ctx)?;
    let link = ctx.state::<Teams>().invitations.invite(&access, &inviter, &input.email, input.role).await?;
    ctx.revalidate_path("/teams/[slug]");
    Ok(InvitationLink { message: format!("Invitation sent to {}.", input.email.trim()), link })
}

#[action(guard = signed_in)]
async fn revoke_invitation(ctx: Ctx, input: InvitationRef) -> Result<()> {
    let access = access(&ctx, &input.slug).await?;
    ctx.state::<Teams>().invitations.revoke(&access, &input.id).await?;
    ctx.revalidate_path("/teams/[slug]");
    Ok(())
}

#[action(guard = signed_in)]
async fn set_member_role(ctx: Ctx, input: SetMemberRole) -> Result<()> {
    let access = access(&ctx, &input.slug).await?;
    ctx.state::<Teams>().service.set_role(&access, &input.user_id, input.role).await?;
    ctx.revalidate_path("/teams/[slug]");
    Ok(())
}

#[action(guard = signed_in)]
async fn remove_member(ctx: Ctx, input: MemberRef) -> Result<()> {
    let access = access(&ctx, &input.slug).await?;
    ctx.state::<Teams>().service.remove(&access, &input.user_id).await?;
    ctx.revalidate_path("/teams/[slug]");
    Ok(())
}

#[action(guard = signed_in)]
async fn leave_team(ctx: Ctx, input: TeamRef) -> Result<()> {
    let access = access(&ctx, &input.slug).await?;
    ctx.state::<Teams>().service.leave(&access, &current_user(&ctx)?).await?;
    Err(redirect("/teams"))
}

#[action(guard = signed_in)]
async fn accept_invitation(ctx: Ctx, input: AcceptInvitation) -> Result<()> {
    let team = ctx.state::<Teams>().invitations.accept(&input.token, &current_user(&ctx)?).await?;
    Err(redirect(format!("/teams/{}", team.slug)))
}
