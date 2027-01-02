use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("halls", |table| {
            table.id();
            table.string("name");
            table.string("door_code").nullable();
            table.boolean("is_guarded");
        })
        .await?;
    tx.schema()
        .create("rooms", |table| {
            table.id();
            table.foreign_id("hall_id").constrained();
            table.string("name");
            table.string("key_code").nullable();
        })
        .await
}
