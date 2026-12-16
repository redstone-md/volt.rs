//! Accounts: email and password, OAuth providers, email verification, password reset, sessions and admin.

pub mod application;
pub mod domain;
mod infrastructure;
mod oauth;
pub mod presentation;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use application::{AccountService, OAuthLinker, RecoveryService, SessionService};
use infrastructure::Repositories;
use oauth::OAuthProviders;

/// The auth services, registered as one piece of state: `ctx.state::<Auth>()`.
pub struct Auth {
    pub accounts: Arc<AccountService>,
    pub sessions: SessionService,
    pub recovery: Arc<RecoveryService>,
    pub linker: OAuthLinker,
    pub providers: OAuthProviders,
}

/// Read access to accounts for other modules, such as listing the members of a team.
#[allow(dead_code, reason = "for modules built on this template")]
pub fn users(services: &Services) -> Arc<dyn domain::UserRepository> {
    Repositories::new(services).users
}

pub struct AuthModule;

#[async_trait::async_trait]
impl Module for AuthModule {
    fn name(&self) -> &'static str {
        "auth"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    #[cfg(feature = "mongodb")]
    async fn ensure_indexes(&self, db: &mongodb::Database) -> voltrs::Result<()> {
        infrastructure::ensure_indexes(db).await
    }

    fn register(&self, app: App, services: &Services) -> App {
        let repos = Arc::new(Repositories::new(services));
        let recovery =
            Arc::new(RecoveryService::new(repos.clone(), services.mailer.clone(), services.config.app_url.clone()));
        let accounts = Arc::new(AccountService::new(repos.clone(), recovery.clone()));
        app.state(Auth {
            sessions: SessionService::new(repos.clone()),
            linker: OAuthLinker::new(repos, accounts.clone()),
            accounts,
            recovery,
            providers: OAuthProviders::new(&services.config),
        })
    }
}
