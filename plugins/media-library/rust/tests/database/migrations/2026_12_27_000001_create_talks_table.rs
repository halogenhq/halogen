use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("talks", |table| {
            table.id();
            table.string("title");
            table.foreign_id("meetup_id").constrained();
        })
        .await
}
