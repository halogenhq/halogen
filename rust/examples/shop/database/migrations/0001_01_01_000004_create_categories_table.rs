//#region getting-started/tutorial/products-2
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table
                .foreign_id("parent_id")
                .nullable()
                .references("categories")
                .null_on_delete();
            table.string("name");
            table.string("slug").unique();
            table.timestamps();

            table.index(["parent_id"]);
        })
        .await
}
//#endregion getting-started/tutorial/products-2
