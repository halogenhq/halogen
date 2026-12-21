//#region test-and-deploy/workers/4
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("imported_rows", |table| {
            table.string("import_id").length(26);
            table.big_integer("line");
            table.primary(["import_id", "line"]);
        })
        .await
}
//#endregion test-and-deploy/workers/4
