use laravel::db::Transaction;

/// The blocks that a category's page on the store is built from, as a JSON list.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("categories", |table| {
            table.json("page").nullable();
        })
        .await
}
