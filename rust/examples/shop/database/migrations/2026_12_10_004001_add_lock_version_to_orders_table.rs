use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("orders", |table| {
            // Counts an order's saves, so that two of the team saving it within the same second
            // still conflict.
            table.big_integer("lock_version").default(0);
        })
        .await
}
