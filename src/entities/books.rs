use serde::{Deserialize, Serialize};
use sea_orm::entity::prelude::*;
use sea_orm::Set;
use chrono::{DateTime, Utc};
use uuid::Uuid;
use async_trait::async_trait;


#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Deserialize, Serialize)]
#[sea_orm(table_name = "books")]
#[allow(unused)]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,

    pub title: String,
    pub description: Option<String>,
    pub isbn: Option<String>,
    pub publication_year: Option<u32>,
    pub edition: u8,
    pub language: String,
    pub page_count: u16,
    pub publisher_id: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
#[allow(unused)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::publishers::Entity",
        from = "Column::PublisherId",
        to = "super::publishers::Column::Id",
        on_update = "Cascade",
        on_delete = "Cascade"
    )]
    Publishers,
}

impl Related<super::publishers::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Publishers.def()
    }
}

#[async_trait]
impl ActiveModelBehavior for ActiveModel {
    fn new() -> Self {
        Self {
            id: Set(Uuid::now_v7()),
            edition: Set(1),
            created_at: Set(Utc::now()),
            ..Default::default()
        }
    }
}