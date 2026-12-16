use std::sync::Arc;

use voltrs::{Error, Result};

use super::recovery::RecoveryService;
use super::secrets::{hash_password, verify_password};
use super::validation::{Validator, normalize_email};
use crate::app::now;
use crate::auth::domain::{Role, User, UserPage};
use crate::auth::infrastructure::Repositories;

/// Registration, password sign-in, profile changes and account removal.
pub struct AccountService {
    repos: Arc<Repositories>,
    recovery: Arc<RecoveryService>,
}

impl AccountService {
    pub fn new(repos: Arc<Repositories>, recovery: Arc<RecoveryService>) -> Self {
        Self { repos, recovery }
    }

    /// Creates an account and emails a verification link. The first account becomes the admin, so nothing is
    /// seeded with known credentials.
    pub async fn register(&self, name: &str, email: &str, password: String) -> Result<User> {
        let email = normalize_email(email);
        Validator::default().name(name).email(&email).password("password", &password).check()?;
        let user = self.create(name.trim(), &email, false, None, Some(password)).await?;
        self.recovery.send_verification(&user).await?;
        Ok(user)
    }

    /// Creates a user row; shared with OAuth sign-up, where the password is `None`.
    pub async fn create(
        &self,
        name: &str,
        email: &str,
        verified: bool,
        image: Option<String>,
        password: Option<String>,
    ) -> Result<User> {
        let password_hash = match password {
            Some(password) => Some(hash_password(password).await?),
            None => None,
        };
        let role = if self.repos.users.count().await? == 0 { Role::Admin } else { Role::Member };
        let user = User {
            id: uuid::Uuid::now_v7().to_string(),
            name: name.to_owned(),
            email: email.to_owned(),
            email_verified: verified,
            image,
            role,
            created_at: now(),
        };
        self.repos.users.create(&user, password_hash.as_deref()).await.map_err(|error| {
            if error.status() == voltrs::StatusCode::CONFLICT {
                Error::validation([("email", "An account with this email already exists")])
            } else {
                error
            }
        })?;
        Ok(user)
    }

    /// The user when the password matches. Unknown emails still pay for a hash, so timing does not reveal
    /// which emails have accounts.
    pub async fn authenticate(&self, email: &str, password: String) -> Result<Option<User>> {
        let user = self.repos.users.by_email(&normalize_email(email)).await?;
        let stored = match &user {
            Some(user) => self.repos.users.password_hash(&user.id).await?,
            None => None,
        };
        let hash = match stored {
            Some(hash) => hash,
            None => hash_password(String::new()).await?,
        };
        let matches = verify_password(password, hash).await?;
        Ok(user.filter(|_| matches))
    }

    pub async fn has_password(&self, user: &User) -> Result<bool> {
        Ok(self.repos.users.password_hash(&user.id).await?.is_some())
    }

    pub async fn update_profile(&self, user: &User, name: &str, image: Option<&str>) -> Result<()> {
        Validator::default().name(name).check()?;
        let image = image.map(str::trim).filter(|url| !url.is_empty());
        if image.is_some_and(|url| !url.starts_with("https://") || url.len() > 500) {
            return Err(Error::validation([("image", "Use an https:// image URL")]));
        }
        self.repos.users.update_profile(&user.id, name.trim(), image).await
    }

    /// Sets a new password; the current one is required when the account has one.
    pub async fn change_password(&self, user: &User, current: Option<String>, new: String) -> Result<()> {
        Validator::default().password("newPassword", &new).check()?;
        if let Some(hash) = self.repos.users.password_hash(&user.id).await? {
            let current = current.unwrap_or_default();
            if !verify_password(current, hash).await? {
                return Err(Error::validation([("currentPassword", "This is not your current password")]));
            }
        }
        let hash = hash_password(new).await?;
        self.repos.users.set_password(&user.id, Some(&hash)).await
    }

    /// Removes the user with everything that belongs to it.
    pub async fn delete(&self, user_id: &str) -> Result<()> {
        self.repos.sessions.revoke_all(user_id, None).await?;
        self.repos.accounts.delete_for_user(user_id).await?;
        self.repos.tokens.delete_for_user(user_id).await?;
        self.repos.users.delete(user_id).await
    }

    pub async fn list(&self, query: &str, page: u64, per_page: u64) -> Result<UserPage> {
        self.repos.users.list(query.trim(), page.saturating_sub(1) * per_page, per_page).await
    }

    pub async fn count(&self) -> Result<u64> {
        self.repos.users.count().await
    }

    /// Admins cannot demote or delete themselves, so the app always keeps one.
    pub async fn set_role(&self, admin: &User, user_id: &str, role: Role) -> Result<()> {
        if admin.id == user_id {
            return Err(Error::bad_request("you cannot change your own role"));
        }
        self.repos.users.set_role(user_id, role).await
    }
}
