use sea_orm_migration::{prelude::*};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261201_192429_create_books_and_publishers_table"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        _manager
            .create_table(
                Table::create()
                    .table(Publishers::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Publishers::Id)
                            .uuid()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Publishers::Name).string().not_null())
                    .col(ColumnDef::new(Publishers::Description).text().null())
                    .col(ColumnDef::new(Publishers::Website).string().null())
                    .col(ColumnDef::new(Publishers::Email).string().null())
                    .col(ColumnDef::new(Publishers::Phone).string().null())
                    .col(ColumnDef::new(Publishers::Address).text().null())
                    .col(ColumnDef::new(Publishers::Country).string().null())
                    .col(
                        ColumnDef::new(Publishers::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Publishers::UpdatedAt)
                            .timestamp_with_time_zone()
                            .null(),
                    )
                    .to_owned(),
            )
            .await?;

        _manager
            .create_table(
                Table::create()
                    .table(Books::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Books::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(Books::Title).string().not_null())
                    .col(ColumnDef::new(Books::Description).text().null())
                    .col(ColumnDef::new(Books::Isbn).string().null())
                    .col(ColumnDef::new(Books::PublicationYear).integer().null())
                    .col(
                        ColumnDef::new(Books::Edition)
                            .integer()
                            .not_null()
                            .default(1),
                    )
                    .col(ColumnDef::new(Books::Language).string().not_null())
                    .col(ColumnDef::new(Books::PageCount).integer().not_null())
                    .col(ColumnDef::new(Books::PublisherId).uuid().not_null())
                    .col(
                        ColumnDef::new(Books::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_books_publishers")
                            .from(Books::Table, Books::PublisherId)
                            .to(Publishers::Table, Publishers::Id)
                            .on_update(ForeignKeyAction::Cascade)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        _manager
            .drop_table(Table::drop().table(Books::Table).to_owned())
            .await?;

        _manager
            .drop_table(Table::drop().table(Publishers::Table).to_owned())
            .await?;

        Ok(())
    }
}

#[derive(DeriveIden)]
enum Publishers {
    Table,
    Id,
    Name,
    Description,
    Website,
    Email,
    Phone,
    Address,
    Country,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum Books {
    Table,
    Id,
    Title,
    Description,
    Isbn,
    PublicationYear,
    Edition,
    Language,
    PageCount,
    PublisherId,
    CreatedAt,
}
