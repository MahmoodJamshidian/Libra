pub use sea_orm_migration::prelude::*;

mod m20261127_131855_create_members_table;
mod m20261130_163557_create_subscriptions_table;
mod m20261201_192429_create_books_and_publishers_table;
mod m20261202_153931_create_categories_table;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261127_131855_create_members_table::Migration),
            Box::new(m20261130_163557_create_subscriptions_table::Migration),
            Box::new(m20261201_192429_create_books_and_publishers_table::Migration),
            Box::new(m20261202_153931_create_categories_table::Migration),
        ]
    }
}
