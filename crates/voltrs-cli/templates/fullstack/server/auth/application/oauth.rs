use std::sync::Arc;

use voltrs::{Error, Result};

use super::accounts::AccountService;
use super::validation::normalize_email;
use crate::app::now;
use crate::auth::domain::{LinkedAccount, User};
use crate::auth::infrastructure::Repositories;

/// What a provider tells us about the person who signed in.
pub struct OAuthProfile {
    pub provider: &'static str,
    pub id: String,
    pub email: Option<String>,
    /// Whether the provider has confirmed that the person owns `email`.
    pub email_verified: bool,
    pub name: String,
    pub image: Option<String>,
}

/// Turns a provider sign-in into a user: an existing link, a new link, or a new account.
pub struct OAuthLinker {
    repos: Arc<Repositories>,
    accounts: Arc<AccountService>,
}

impl OAuthLinker {
    pub fn new(repos: Arc<Repositories>, accounts: Arc<AccountService>) -> Self {
        Self { repos, accounts }
    }

    /// `current` is the signed-in user when the sign-in links a provider from the settings page.
    pub async fn sign_in(&self, profile: OAuthProfile, current: Option<User>) -> Result<User> {
        if let Some(linked) = self.repos.accounts.find(profile.provider, &profile.id).await? {
            if current.as_ref().is_some_and(|user| user.id != linked.user_id) {
                return Err(Error::conflict("this account is already linked to another user"));
            }
            return self
                .repos
                .users
                .by_id(&linked.user_id)
                .await?
                .ok_or_else(|| Error::unauthorized("account removed"));
        }
        let user = match current {
            Some(user) => user,
            None => self.user_for(&profile).await?,
        };
        let link = LinkedAccount {
            provider: profile.provider.to_owned(),
            provider_account_id: profile.id,
            user_id: user.id.clone(),
            created_at: now(),
        };
        self.repos.accounts.link(&link).await?;
        Ok(user)
    }

    /// An existing user with the same verified email, or a new one.
    async fn user_for(&self, profile: &OAuthProfile) -> Result<User> {
        let email = profile
            .email
            .as_deref()
            .map(normalize_email)
            .filter(|_| profile.email_verified)
            .ok_or_else(|| Error::bad_request("your account at this provider has no verified email address"))?;
        let Some(existing) = self.repos.users.by_email(&email).await? else {
            return self.accounts.create(&profile.name, &email, true, profile.image.clone(), None).await;
        };
        if !existing.email_verified {
            // Someone registered this address without proving it; the provider just did. Their password and
            // sessions go, so an account created in advance by someone else cannot be taken over this way.
            self.repos.users.set_password(&existing.id, None).await?;
            self.repos.sessions.revoke_all(&existing.id, None).await?;
            self.repos.users.mark_verified(&existing.id).await?;
        }
        Ok(User { email_verified: true, ..existing })
    }

    pub async fn linked(&self, user: &User) -> Result<Vec<LinkedAccount>> {
        self.repos.accounts.for_user(&user.id).await
    }

    /// Unlinks a provider unless it is the last way to sign in.
    pub async fn unlink(&self, user: &User, provider: &str) -> Result<()> {
        let linked = self.repos.accounts.for_user(&user.id).await?;
        let others = linked.iter().filter(|account| account.provider != provider).count();
        if others == 0 && !self.accounts.has_password(user).await? {
            return Err(Error::bad_request("set a password before removing your last sign-in method"));
        }
        self.repos.accounts.unlink(&user.id, provider).await
    }
}
