use async_trait::async_trait;
use voltrs::Result;

use super::{LinkedAccount, Role, Session, Token, TokenPurpose, User, UserPage};

/// Accounts. `create` fails with a 409 when the email is taken.
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(&self, user: &User, password_hash: Option<&str>) -> Result<()>;
    async fn by_id(&self, id: &str) -> Result<Option<User>>;
    async fn by_email(&self, email: &str) -> Result<Option<User>>;
    async fn password_hash(&self, id: &str) -> Result<Option<String>>;
    /// `None` removes the password, leaving only OAuth sign-in.
    async fn set_password(&self, id: &str, hash: Option<&str>) -> Result<()>;
    async fn update_profile(&self, id: &str, name: &str, image: Option<&str>) -> Result<()>;
    async fn mark_verified(&self, id: &str) -> Result<()>;
    async fn set_role(&self, id: &str, role: Role) -> Result<()>;
    /// Newest first; `query` matches name or email.
    async fn list(&self, query: &str, offset: u64, limit: u64) -> Result<UserPage>;
    async fn count(&self) -> Result<u64>;
    async fn delete(&self, id: &str) -> Result<()>;
}

/// OAuth accounts linked to users.
#[async_trait]
pub trait AccountRepository: Send + Sync {
    async fn find(&self, provider: &str, provider_account_id: &str) -> Result<Option<LinkedAccount>>;
    async fn link(&self, account: &LinkedAccount) -> Result<()>;
    async fn for_user(&self, user_id: &str) -> Result<Vec<LinkedAccount>>;
    async fn unlink(&self, user_id: &str, provider: &str) -> Result<()>;
    async fn delete_for_user(&self, user_id: &str) -> Result<()>;
}

/// One-time email tokens.
#[async_trait]
pub trait TokenRepository: Send + Sync {
    async fn store(&self, token: &Token) -> Result<()>;
    /// Removes the token and returns it if it existed for that purpose; expiry is checked by the caller.
    async fn take(&self, hash: &str, purpose: TokenPurpose) -> Result<Option<Token>>;
    async fn delete_for_user(&self, user_id: &str) -> Result<()>;
}

/// Server-side sessions, in the database or in Redis.
#[async_trait]
pub trait SessionRepository: Send + Sync {
    async fn create(&self, session: &Session) -> Result<()>;
    /// The session if it exists and has not expired.
    async fn get(&self, id: &str) -> Result<Option<Session>>;
    async fn for_user(&self, user_id: &str) -> Result<Vec<Session>>;
    async fn revoke(&self, user_id: &str, id: &str) -> Result<()>;
    /// Revokes every session of the user except `keep`.
    async fn revoke_all(&self, user_id: &str, keep: Option<&str>) -> Result<()>;
}
