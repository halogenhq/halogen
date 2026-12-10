use laravel::db::Transaction;

/// Where a category stands among its siblings in the store's menu, which the team sets by dragging
/// the categories list's rows.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("categories", |table| {
            table.integer("position").default(0);
        })
        .await
}
