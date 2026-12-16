use std::sync::Arc;

use voltrs::{Error, Result, not_found};

use crate::app::now;
use crate::auth::domain::{User, UserRepository};
use crate::modules::teams::domain::{Member, MemberRole, Subscription, Team, TeamRepository, TeamSummary};

/// A team as seen by one member.
pub struct TeamAccess {
    pub team: Team,
    pub role: MemberRole,
}

impl TeamAccess {
    /// Refuses the request unless the member has at least `role`.
    pub fn require(&self, role: MemberRole) -> Result<()> {
        if self.role >= role {
            Ok(())
        } else {
            Err(Error::forbidden(format!("only a team {} can do this", role.as_str())))
        }
    }
}

/// Creating teams, listing them, and managing members.
pub struct TeamService {
    teams: Arc<dyn TeamRepository>,
    users: Arc<dyn UserRepository>,
}

impl TeamService {
    pub fn new(teams: Arc<dyn TeamRepository>, users: Arc<dyn UserRepository>) -> Self {
        Self { teams, users }
    }

    pub fn repository(&self) -> &Arc<dyn TeamRepository> {
        &self.teams
    }

    /// Creates a team owned by `owner`; the URL comes from the name, with a suffix when it is taken.
    pub async fn create(&self, owner: &User, name: &str) -> Result<Team> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 48 {
            return Err(Error::validation([("name", "Enter a name of up to 48 characters")]));
        }
        let base = slugify(name);
        for attempt in 0..3 {
            let slug = if attempt == 0 {
                base.clone()
            } else {
                format!("{base}-{}", &uuid::Uuid::new_v4().simple().to_string()[..4])
            };
            let team = Team {
                id: uuid::Uuid::now_v7().to_string(),
                name: name.to_owned(),
                slug,
                subscription: Subscription { plan: "free".into(), ..Subscription::default() },
                created_at: now(),
            };
            match self.teams.create(&team, &owner.id).await {
                Ok(()) => return Ok(team),
                Err(error) if error.status() == voltrs::StatusCode::CONFLICT => continue,
                Err(error) => return Err(error),
            }
        }
        Err(Error::conflict("could not find a free URL for this team"))
    }

    /// The user's teams, oldest first.
    pub async fn list(&self, user: &User) -> Result<Vec<TeamSummary>> {
        let memberships = self.teams.memberships(&user.id).await?;
        let ids: Vec<String> = memberships.iter().map(|(id, _)| id.clone()).collect();
        let mut summaries = Vec::new();
        for team in self.teams.teams(&ids).await? {
            let role = memberships.iter().find(|(id, _)| *id == team.id).map(|(_, role)| *role);
            let members = self.teams.members(&team.id).await?.len() as u64;
            summaries.push(TeamSummary { role: role.unwrap_or(MemberRole::Member), members, team });
        }
        summaries.sort_by_key(|summary| summary.team.created_at);
        Ok(summaries)
    }

    /// The team behind `slug` if the user is a member; others get a 404 so team URLs reveal nothing.
    pub async fn access(&self, slug: &str, user: &User) -> Result<TeamAccess> {
        let team = self.teams.by_slug(slug).await?.ok_or_else(not_found)?;
        let role = self.teams.role(&team.id, &user.id).await?.ok_or_else(not_found)?;
        Ok(TeamAccess { team, role })
    }

    /// Members with their names; accounts deleted since are left out.
    pub async fn members(&self, team: &Team) -> Result<Vec<Member>> {
        let mut members = Vec::new();
        for (user_id, role, joined_at) in self.teams.members(&team.id).await? {
            if let Some(user) = self.users.by_id(&user_id).await? {
                members.push(Member { user_id, name: user.name, email: user.email, role, joined_at });
            }
        }
        members.sort_by(|a, b| b.role.cmp(&a.role).then(a.joined_at.cmp(&b.joined_at)));
        Ok(members)
    }

    pub async fn rename(&self, access: &TeamAccess, name: &str) -> Result<()> {
        access.require(MemberRole::Admin)?;
        if name.trim().is_empty() || name.trim().chars().count() > 48 {
            return Err(Error::validation([("name", "Enter a name of up to 48 characters")]));
        }
        self.teams.rename(&access.team.id, name.trim()).await
    }

    pub async fn delete(&self, access: &TeamAccess) -> Result<()> {
        access.require(MemberRole::Owner)?;
        if access.team.subscription.status == "active" {
            return Err(Error::bad_request("cancel the subscription before deleting the team"));
        }
        self.teams.delete(&access.team.id).await
    }

    /// Admins switch members between member and admin; ownership does not change here.
    pub async fn set_role(&self, access: &TeamAccess, user_id: &str, role: MemberRole) -> Result<()> {
        access.require(MemberRole::Admin)?;
        let current = self.teams.role(&access.team.id, user_id).await?.ok_or_else(not_found)?;
        if current == MemberRole::Owner || role == MemberRole::Owner {
            return Err(Error::bad_request("the owner's role cannot change"));
        }
        self.teams.set_role(&access.team.id, user_id, role).await
    }

    pub async fn remove(&self, access: &TeamAccess, user_id: &str) -> Result<()> {
        access.require(MemberRole::Admin)?;
        if self.teams.role(&access.team.id, user_id).await? == Some(MemberRole::Owner) {
            return Err(Error::bad_request("the owner cannot be removed"));
        }
        self.teams.remove_member(&access.team.id, user_id).await
    }

    pub async fn leave(&self, access: &TeamAccess, user: &User) -> Result<()> {
        if access.role == MemberRole::Owner {
            return Err(Error::bad_request("the owner cannot leave; delete the team instead"));
        }
        self.teams.remove_member(&access.team.id, &user.id).await
    }
}

/// Lowercase letters, digits and single hyphens, at most 40 characters.
fn slugify(name: &str) -> String {
    let mut slug = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    let slug: String = slug.trim_end_matches('-').chars().take(40).collect();
    if slug.is_empty() { "team".into() } else { slug }
}
