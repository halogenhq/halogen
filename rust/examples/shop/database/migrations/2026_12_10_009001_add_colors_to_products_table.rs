use laravel::db::Transaction;

/// The colors a product comes in, as CSS colors.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            table.json("colors").nullable();
        })
        .await
}
