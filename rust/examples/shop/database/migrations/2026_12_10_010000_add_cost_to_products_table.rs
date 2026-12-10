use laravel::db::Transaction;

/// What the shop pays its supplier for a product.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            table.decimal("cost", 10, 2).nullable();
        })
        .await
}
