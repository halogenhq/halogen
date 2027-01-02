use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("programmes", |table| {
            table.id();
            table.string("name");
            table.boolean("is_embargoed");
        })
        .await?;
    tx.schema()
        .create("speakers", |table| {
            table.id();
            table.string("name");
        })
        .await?;
    tx.schema()
        .create("talks", |table| {
            table.id();
            table.foreign_id("programme_id").constrained();
            table.foreign_id("speaker_id").constrained();
            table.string("title");
        })
        .await?;
    tx.schema()
        .create("recordings", |table| {
            table.id();
            table.foreign_id("talk_id").constrained();
        })
        .await
}
