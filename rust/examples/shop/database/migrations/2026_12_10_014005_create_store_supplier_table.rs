use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("store_supplier", |table| {
            table.foreign_id("store_id").constrained().cascade_on_delete();
            table.foreign_id("supplier_id").constrained().cascade_on_delete();
            table.unique(["store_id", "supplier_id"]);
        })
        .await
}
