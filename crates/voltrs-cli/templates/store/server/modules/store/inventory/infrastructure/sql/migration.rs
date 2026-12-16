use sea_orm_migration::prelude::*;

use super::entities::{level, movement, warehouse};
use crate::modules::store::shared::EntityTables;

pub struct CreateInventory;

impl MigrationName for CreateInventory {
    fn name(&self) -> &str {
        "m20260201_000002_create_store_inventory"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateInventory {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let tables = EntityTables::new(manager);
        tables.create(warehouse::Entity).await?;
        tables.create(level::Entity).await?;
        tables.create(movement::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let tables = EntityTables::new(manager);
        tables.drop(movement::Entity).await?;
        tables.drop(level::Entity).await?;
        tables.drop(warehouse::Entity).await
    }
}
