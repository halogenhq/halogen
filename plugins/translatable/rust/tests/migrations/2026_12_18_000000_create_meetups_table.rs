use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("meetups", |table| {
            table.id();
            table.json("title");
            table.string("city");
            table.json("briefing").nullable();
        })
        .await
}
