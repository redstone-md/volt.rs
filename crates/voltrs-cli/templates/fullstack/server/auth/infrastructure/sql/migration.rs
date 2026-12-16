use sea_orm_migration::prelude::*;

use super::entities::{account, session, token, user};
use crate::db::schema::{create_table, drop_tables};

/// Creates the users, OAuth accounts, email tokens and sessions tables from their entities.
pub struct CreateAuthTables;

impl MigrationName for CreateAuthTables {
    fn name(&self) -> &str {
        "m20260101_000001_create_auth_tables"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateAuthTables {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, user::Entity).await?;
        create_table(manager, account::Entity).await?;
        create_table(manager, token::Entity).await?;
        create_table(manager, session::Entity).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["sessions", "auth_tokens", "oauth_accounts", "users"]).await
    }
}
