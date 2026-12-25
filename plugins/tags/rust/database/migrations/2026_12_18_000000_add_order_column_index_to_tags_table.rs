use laravel::db::Transaction;

/// The order that the Tags pages list a type's tags in, which Spatie's table doesn't index.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tags", |table| {
            table.index(["order_column"]);
        })
        .await
}
