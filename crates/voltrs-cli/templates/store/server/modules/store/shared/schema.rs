use sea_orm::{EntityTrait, Schema};
use sea_orm_migration::prelude::*;

/// Creates the table of each entity with its indexes, in the dialect of the connected database.
pub struct EntityTables<'a> {
    manager: &'a SchemaManager<'a>,
    schema: Schema,
}

impl<'a> EntityTables<'a> {
    pub fn new(manager: &'a SchemaManager<'a>) -> Self {
        Self { schema: Schema::new(manager.get_database_backend()), manager }
    }

    pub async fn create<E: EntityTrait>(&self, entity: E) -> Result<(), DbErr> {
        self.manager.create_table(self.schema.create_table_from_entity(entity).if_not_exists().to_owned()).await?;
        for mut index in self.schema.create_index_from_entity(entity) {
            self.manager.create_index(index.if_not_exists().to_owned()).await?;
        }
        Ok(())
    }

    pub async fn drop<E: EntityTrait>(&self, entity: E) -> Result<(), DbErr> {
        self.manager.drop_table(Table::drop().table(entity).if_exists().to_owned()).await
    }
}
