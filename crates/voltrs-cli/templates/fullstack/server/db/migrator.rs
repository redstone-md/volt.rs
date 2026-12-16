use sea_orm_migration::{MigrationTrait, MigratorTrait};

/// Runs the migrations of every module in `modules.rs`, keeping track of applied ones in `seaql_migrations`.
pub struct Migrator;

impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        crate::modules::modules().iter().flat_map(|module| module.migrations()).collect()
    }
}
