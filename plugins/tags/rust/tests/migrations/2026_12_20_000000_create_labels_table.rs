use laravel::db::Transaction;

/// The application's own tag model's table, beside Spatie's `tags`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("labels", |table| {
            table.id();
            table.json("name");
            table.json("slug");
            table.string("type").nullable();
            table.integer("order_column").nullable();
        })
        .await
}
