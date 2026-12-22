use laravel::db::Transaction;

/// The shelf's icon in the store's menu, by its name, which the team picks on the category's form.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("categories", |table| {
            table.string("icon").nullable();
        })
        .await
}
