use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subscriptions", |table| {
            table.id();
            table.foreign_id("store_id").constrained().cascade_on_delete();
            table.timestamp("ends_at");
            table.timestamps();
        })
        .await
}
