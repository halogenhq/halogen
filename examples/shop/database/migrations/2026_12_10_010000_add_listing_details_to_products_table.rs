use laravel::db::Transaction;

/// What a product's View page shows beyond its form: what the shop pays for it, the colors it comes in,
/// the words the store's search matches, its specifications, and the JSON-LD that search engines read.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            table.decimal("cost", 10, 2).nullable();
            table.json("colors").nullable();
            table.text("keywords").nullable();
            table.json("specifications").nullable();
            table.text("structured_data").nullable();
        })
        .await
}
