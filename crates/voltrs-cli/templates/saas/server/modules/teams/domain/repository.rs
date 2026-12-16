use async_trait::async_trait;
use voltrs::Result;

use super::{Invitation, MemberRole, Subscription, Team};

/// Teams, memberships and invitations. Member names come from the users the auth module stores.
#[async_trait]
pub trait TeamRepository: Send + Sync {
    /// Creates the team with `owner` as its first member; a taken slug is a 409.
    async fn create(&self, team: &Team, owner: &str) -> Result<()>;
    async fn by_slug(&self, slug: &str) -> Result<Option<Team>>;
    async fn by_customer(&self, customer_id: &str) -> Result<Option<Team>>;
    async fn rename(&self, team_id: &str, name: &str) -> Result<()>;
    async fn delete(&self, team_id: &str) -> Result<()>;
    async fn set_subscription(&self, team_id: &str, subscription: &Subscription) -> Result<()>;

    /// `(team_id, role)` of every team the user belongs to.
    async fn memberships(&self, user_id: &str) -> Result<Vec<(String, MemberRole)>>;
    async fn teams(&self, ids: &[String]) -> Result<Vec<Team>>;
    /// `(user_id, role, joined_at)` of the members of a team.
    async fn members(&self, team_id: &str) -> Result<Vec<(String, MemberRole, i64)>>;
    async fn role(&self, team_id: &str, user_id: &str) -> Result<Option<MemberRole>>;
    async fn add_member(&self, team_id: &str, user_id: &str, role: MemberRole) -> Result<()>;
    async fn set_role(&self, team_id: &str, user_id: &str, role: MemberRole) -> Result<()>;
    async fn remove_member(&self, team_id: &str, user_id: &str) -> Result<()>;

    async fn invite(&self, invitation: &Invitation) -> Result<()>;
    async fn invitations(&self, team_id: &str) -> Result<Vec<Invitation>>;
    async fn invitation_by_token(&self, token_hash: &str) -> Result<Option<Invitation>>;
    async fn delete_invitation(&self, id: &str) -> Result<()>;
}
