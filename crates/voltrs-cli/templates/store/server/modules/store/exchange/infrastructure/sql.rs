use async_trait::async_trait;
use sea_orm::ActiveValue::Set;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use sea_orm_migration::prelude::{DbErr, MigrationName, MigrationTrait, SchemaManager};
use voltrs::Result;

use crate::modules::store::exchange::domain::{ApiKey, ApiKeyRepository};
use crate::modules::store::shared::{EntityTables, db_error};

mod entity {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "store_api_keys")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        pub name: String,
        #[sea_orm(unique)]
        pub prefix: String,
        pub hash: String,
        pub created_at: i64,
        pub last_used_at: Option<i64>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub struct CreateApiKeys;

impl MigrationName for CreateApiKeys {
    fn name(&self) -> &str {
        "m20260201_000004_create_store_api_keys"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateApiKeys {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        EntityTables::new(manager).create(entity::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        EntityTables::new(manager).drop(entity::Entity).await
    }
}

/// API keys in SQLite, PostgreSQL or MySQL.
pub struct SqlApiKeyRepository {
    db: DatabaseConnection,
}

impl SqlApiKeyRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn key_from(m: entity::Model) -> ApiKey {
    ApiKey {
        id: m.id,
        name: m.name,
        prefix: m.prefix,
        hash: m.hash,
        created_at: m.created_at,
        last_used_at: m.last_used_at,
    }
}

#[async_trait]
impl ApiKeyRepository for SqlApiKeyRepository {
    async fn list(&self) -> Result<Vec<ApiKey>> {
        Ok(entity::Entity::find().all(&self.db).await.map_err(db_error)?.into_iter().map(key_from).collect())
    }

    async fn by_prefix(&self, prefix: &str) -> Result<Option<ApiKey>> {
        let found = entity::Entity::find().filter(entity::Column::Prefix.eq(prefix)).one(&self.db).await;
        Ok(found.map_err(db_error)?.map(key_from))
    }

    async fn insert(&self, key: &ApiKey) -> Result<()> {
        let model = entity::ActiveModel {
            id: Set(key.id.clone()),
            name: Set(key.name.clone()),
            prefix: Set(key.prefix.clone()),
            hash: Set(key.hash.clone()),
            created_at: Set(key.created_at),
            last_used_at: Set(key.last_used_at),
        };
        entity::Entity::insert(model).exec(&self.db).await.map_err(db_error)?;
        Ok(())
    }

    async fn touch(&self, id: &str, at: i64) -> Result<()> {
        let model = entity::ActiveModel { id: Set(id.to_owned()), last_used_at: Set(Some(at)), ..Default::default() };
        entity::Entity::update(model).exec(&self.db).await.map_err(db_error)?;
        Ok(())
    }

    async fn delete(&self, id: &str) -> Result<()> {
        entity::Entity::delete_by_id(id).exec(&self.db).await.map_err(db_error)?;
        Ok(())
    }
}
