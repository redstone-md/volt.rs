use std::sync::Arc;

use voltrs::Result;

use super::secrets::{digest, random_token};
use crate::app::now;
use crate::auth::domain::{Session, User};
use crate::auth::infrastructure::Repositories;

/// How long a sign-in lasts, in seconds.
pub const SESSION_TTL: i64 = 30 * 24 * 60 * 60;

/// Server-side sessions. The cookie carries a random secret; the store keys sessions by its hash.
pub struct SessionService {
    repos: Arc<Repositories>,
}

impl SessionService {
    pub fn new(repos: Arc<Repositories>) -> Self {
        Self { repos }
    }

    /// Starts a session and returns the secret for the cookie.
    pub async fn start(&self, user: &User, user_agent: &str) -> Result<String> {
        let secret = random_token();
        let created_at = now();
        let session = Session {
            id: digest(&secret),
            user_id: user.id.clone(),
            user_agent: user_agent.chars().take(200).collect(),
            created_at,
            expires_at: created_at + SESSION_TTL,
        };
        self.repos.sessions.create(&session).await?;
        Ok(secret)
    }

    /// The live session and its user for the secret from a cookie.
    pub async fn resolve(&self, secret: &str) -> Result<Option<(Session, User)>> {
        let Some(session) = self.repos.sessions.get(&digest(secret)).await? else { return Ok(None) };
        Ok(self.repos.users.by_id(&session.user_id).await?.map(|user| (session, user)))
    }

    pub async fn list(&self, user: &User) -> Result<Vec<Session>> {
        self.repos.sessions.for_user(&user.id).await
    }

    pub async fn revoke(&self, user: &User, id: &str) -> Result<()> {
        self.repos.sessions.revoke(&user.id, id).await
    }

    pub async fn revoke_others(&self, user: &User, current: &Session) -> Result<()> {
        self.repos.sessions.revoke_all(&user.id, Some(&current.id)).await
    }
}
