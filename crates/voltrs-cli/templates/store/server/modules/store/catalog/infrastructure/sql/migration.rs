use sea_orm_migration::prelude::*;

use super::entities::{category, product, variant};
use crate::modules::store::shared::EntityTables;

pub struct CreateCatalog;

impl MigrationName for CreateCatalog {
    fn name(&self) -> &str {
        "m20260201_000001_create_store_catalog"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateCatalog {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let tables = EntityTables::new(manager);
        tables.create(category::Entity).await?;
        tables.create(product::Entity).await?;
        tables.create(variant::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let tables = EntityTables::new(manager);
        tables.drop(variant::Entity).await?;
        tables.drop(product::Entity).await?;
        tables.drop(category::Entity).await
    }
}
