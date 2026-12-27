//#region resources/file-library/migration
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("folders", |table| {
            table.id();
            table.string("name");
            table
                .foreign_id("parent_id")
                .nullable()
                .references("folders");
        })
        .await?;
    tx.schema()
        .create("assets", |table| {
            table.id();
            table.string("title");
            table.string("file");
            table.foreign_id("folder_id").nullable().constrained();
        })
        .await?;
    tx.schema()
        .create("campaigns", |table| {
            table.id();
            table.string("name");
            table.foreign_id("picture_id").references("assets");
        })
        .await
}
//#endregion resources/file-library/migration
