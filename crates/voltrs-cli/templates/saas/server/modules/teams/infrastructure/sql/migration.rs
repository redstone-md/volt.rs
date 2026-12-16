use sea_orm_migration::prelude::*;

use super::entities::{invitation, membership, team};
use crate::db::schema::{create_table, drop_tables};

/// Creates the teams, team members and invitations tables.
pub struct CreateTeamTables;

impl MigrationName for CreateTeamTables {
    fn name(&self) -> &str {
        "m20260101_000101_create_team_tables"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateTeamTables {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, team::Entity).await?;
        create_table(manager, membership::Entity).await?;
        create_table(manager, invitation::Entity).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["team_invitations", "team_members", "teams"]).await
    }
}
