//! Teams: workspaces with members, roles and email invitations. Billing attaches a plan to each team.

pub mod application;
pub mod domain;
mod infrastructure;
mod presentation;

use voltrs::App;

use crate::app::{Module, Services};
use application::{InvitationService, TeamService};
pub use infrastructure::repository;

/// The teams services, registered as one piece of state: `ctx.state::<Teams>()`.
pub struct Teams {
    pub service: TeamService,
    pub invitations: InvitationService,
}

impl Teams {
    pub fn new(services: &Services) -> Self {
        let repository = infrastructure::repository(&services.db);
        Self {
            service: TeamService::new(repository.clone(), crate::auth::users(services)),
            invitations: InvitationService::new(repository, services.mailer.clone(), services.config.app_url.clone()),
        }
    }
}

pub struct TeamsModule;

#[async_trait::async_trait]
impl Module for TeamsModule {
    fn name(&self) -> &'static str {
        "teams"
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
        app.state(Teams::new(services))
    }
}
