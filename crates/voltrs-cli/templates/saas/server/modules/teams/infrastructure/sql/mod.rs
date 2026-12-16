//! The teams repository on SQLite, PostgreSQL and MySQL.

mod entities;
mod migration;
mod teams;

pub use teams::SqlTeams;

pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreateTeamTables)]
}
