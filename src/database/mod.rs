use sea_orm::{Database, DatabaseConnection};

#[allow(unused)]
pub async fn connect(database_url: &str) -> Result<DatabaseConnection, sea_orm::DbErr> {
    Database::connect(database_url).await
}