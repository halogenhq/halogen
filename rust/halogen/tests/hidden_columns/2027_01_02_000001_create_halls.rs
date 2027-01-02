use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("halls", |table| {
            table.id();
            table.string("name");
            table.string("door_code").nullable();
            table.boolean("is_guarded");
            table.json("exits").nullable();
            table.json("signs").nullable();
        })
        .await?;
    tx.schema()
        .create("rooms", |table| {
            table.id();
            table.foreign_id("hall_id").constrained();
            table.string("name");
            table.string("key_code").nullable();
            table.string("alarm").nullable();
        })
        .await?;
    tx.schema()
        .create("lockers", |table| {
            table.id();
            table.foreign_id("room_id").constrained();
            table.string("name");
            table.string("combination").nullable();
        })
        .await?;
    tx.schema()
        .create("guards", |table| {
            table.id();
            table.string("name");
        })
        .await?;
    tx.schema()
        .create("guard_hall", |table| {
            table.foreign_id("guard_id").constrained();
            table.foreign_id("hall_id").constrained();
            table.string("starts_at");
            table.string("badge").nullable();
        })
        .await
}
