use laravel::db::Transaction;

/// The line under a product's name on the store page, in each of the shop's languages.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            table.json("summary").nullable();
        })
        .await
}
