use laravel::db::Transaction;

/// What the store page shows of a product beyond its description: the words its search matches, its
/// specifications, and the JSON-LD that search engines read.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            table.text("keywords").nullable();
            table.json("specifications").nullable();
            table.text("structured_data").nullable();
        })
        .await
}
