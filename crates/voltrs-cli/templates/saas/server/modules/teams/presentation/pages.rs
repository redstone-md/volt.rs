use voltrs::prelude::*;

use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::modules::teams::Teams;
use crate::modules::teams::domain::{Invitation, Member, MemberRole, Team, TeamSummary};

#[model]
struct TeamsPage {
    viewer: User,
    teams: Vec<TeamSummary>,
}

#[model]
struct TeamPage {
    viewer: User,
    team: Team,
    role: MemberRole,
    members: Vec<Member>,
    invitations: Vec<Invitation>,
}

#[model]
struct InvitePage {
    viewer: User,
    token: String,
    team: Option<Team>,
    email: Option<String>,
    error: Option<String>,
}

#[loader("/teams", guard = signed_in)]
async fn teams(ctx: Ctx) -> Result<TeamsPage> {
    let viewer = current_user(&ctx)?;
    Ok(TeamsPage { teams: ctx.state::<Teams>().service.list(&viewer).await?, viewer })
}

#[loader("/teams/[slug]", guard = signed_in)]
async fn team(ctx: Ctx) -> Result<TeamPage> {
    let viewer = current_user(&ctx)?;
    let teams = ctx.state::<Teams>();
    let access = teams.service.access(ctx.param("slug").unwrap_or_default(), &viewer).await?;
    // Members see who is in the team; only admins see pending invitations.
    let invitations =
        if access.role >= MemberRole::Admin { teams.invitations.pending(&access).await? } else { Vec::new() };
    Ok(TeamPage {
        members: teams.service.members(&access.team).await?,
        invitations,
        role: access.role,
        team: access.team,
        viewer,
    })
}

/// Shows whose invitation it is before the user accepts it with a click.
#[loader("/invite", guard = signed_in)]
async fn invite(ctx: Ctx) -> Result<InvitePage> {
    let viewer = current_user(&ctx)?;
    let token = ctx.query_param("token").unwrap_or_default();
    let page = match ctx.state::<Teams>().invitations.preview(&token).await {
        Ok((invitation, team)) => {
            InvitePage { viewer, token, team: Some(team), email: Some(invitation.email), error: None }
        }
        Err(error) => InvitePage { viewer, token, team: None, email: None, error: Some(error.message().to_owned()) },
    };
    Ok(page)
}
