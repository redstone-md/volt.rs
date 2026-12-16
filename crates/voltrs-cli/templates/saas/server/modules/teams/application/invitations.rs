use std::sync::Arc;

use voltrs::{Error, Result};

use super::TeamAccess;
use crate::app::now;
use crate::auth::application::secrets::{digest, random_token};
use crate::auth::domain::User;
use crate::mail::{Email, Mailer};
use crate::modules::billing::plans::Plan;
use crate::modules::teams::domain::{Invitation, MemberRole, Team, TeamRepository};

const INVITATION_TTL: i64 = 7 * 24 * 60 * 60;
const APP_NAME: &str = "{{name}}";

/// Invitations by email: a link that adds whoever signs in with that address to the team.
pub struct InvitationService {
    teams: Arc<dyn TeamRepository>,
    mailer: Mailer,
    app_url: String,
}

impl InvitationService {
    pub fn new(teams: Arc<dyn TeamRepository>, mailer: Mailer, app_url: String) -> Self {
        Self { teams, mailer, app_url }
    }

    /// Emails an invitation and returns its link, so admins can also share it themselves.
    pub async fn invite(&self, access: &TeamAccess, inviter: &User, email: &str, role: MemberRole) -> Result<String> {
        access.require(MemberRole::Admin)?;
        let email = email.trim().to_lowercase();
        if !email.contains('@') || email.len() > 254 {
            return Err(Error::validation([("email", "Enter a valid email address")]));
        }
        if role == MemberRole::Owner {
            return Err(Error::validation([("role", "Invite as a member or an admin")]));
        }
        let seats = Plan::find(&access.team.subscription.plan).seats;
        let taken =
            self.teams.members(&access.team.id).await?.len() + self.teams.invitations(&access.team.id).await?.len();
        if taken as u32 >= seats {
            return Err(Error::validation([("email", "Your plan has no free seats; upgrade it on the billing page")]));
        }
        let token = random_token();
        let invitation = Invitation {
            id: uuid::Uuid::now_v7().to_string(),
            team_id: access.team.id.clone(),
            email: email.clone(),
            role,
            token_hash: digest(&token),
            expires_at: now() + INVITATION_TTL,
        };
        self.teams.invite(&invitation).await?;
        let link = format!("{}/invite?token={token}", self.app_url);
        let body = format!(
            "{} invited you to join {} on {APP_NAME}.\n\nAccept the invitation:\n{link}\n\nThe link works for 7 days.",
            inviter.name, access.team.name
        );
        self.mailer
            .send(Email { to: email, subject: format!("Join {} on {APP_NAME}", access.team.name), body })
            .await?;
        Ok(link)
    }

    pub async fn pending(&self, access: &TeamAccess) -> Result<Vec<Invitation>> {
        self.teams.invitations(&access.team.id).await
    }

    pub async fn revoke(&self, access: &TeamAccess, id: &str) -> Result<()> {
        access.require(MemberRole::Admin)?;
        let pending = self.teams.invitations(&access.team.id).await?;
        if pending.iter().any(|invitation| invitation.id == id) {
            self.teams.delete_invitation(id).await?;
        }
        Ok(())
    }

    /// The invitation and its team, if the token is live.
    pub async fn preview(&self, token: &str) -> Result<(Invitation, Team)> {
        let invalid = || Error::bad_request("This invitation is invalid or has expired");
        let invitation = self.teams.invitation_by_token(&digest(token)).await?.ok_or_else(invalid)?;
        if invitation.expires_at <= now() {
            return Err(invalid());
        }
        let team = self.teams.teams(std::slice::from_ref(&invitation.team_id)).await?.into_iter().next();
        Ok((invitation, team.ok_or_else(invalid)?))
    }

    /// Adds the user to the team. The invitation names an address; only the account with it may accept.
    pub async fn accept(&self, token: &str, user: &User) -> Result<Team> {
        let (invitation, team) = self.preview(token).await?;
        if !user.email.eq_ignore_ascii_case(&invitation.email) {
            return Err(Error::forbidden(format!("this invitation is for {}", invitation.email)));
        }
        self.teams.add_member(&team.id, &user.id, invitation.role).await?;
        self.teams.delete_invitation(&invitation.id).await?;
        Ok(team)
    }
}
