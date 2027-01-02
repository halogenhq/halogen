use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("talks", |table| {
            table.id();
            table.string("title");
            table.boolean("is_announced");
        })
        .await?;
    tx.schema()
        .create("recordings", |table| {
            table.id();
            table.foreign_id("talk_id").constrained();
            table.string("format");
            table.timestamp("deleted_at").nullable();
        })
        .await
}
