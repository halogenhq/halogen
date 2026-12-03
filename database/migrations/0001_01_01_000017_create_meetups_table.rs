use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("meetups", |table| {
            table.id();
            table.string("title");
            table.string("kind").default("talk");
            table.string("color").nullable();
            table.json("topics").default("[]");
            table.string("keywords").nullable();
            table.json("details").default("{}");
            table.json("audiences").default("[]");
            table.time("starts_at");
            table.time("ends_at").nullable();
            table.boolean("online").default(false);
            table.string("stream_url").nullable();
            table.timestamps();
        })
        .await
}
