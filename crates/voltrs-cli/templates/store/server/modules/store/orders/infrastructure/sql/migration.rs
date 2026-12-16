use sea_orm_migration::prelude::*;

use super::entity::Entity;
use crate::modules::store::shared::EntityTables;

pub struct CreateOrders;

impl MigrationName for CreateOrders {
    fn name(&self) -> &str {
        "m20260201_000003_create_store_orders"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateOrders {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        EntityTables::new(manager).create(Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        EntityTables::new(manager).drop(Entity).await
    }
}
