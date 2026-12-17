use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("halogen_fixture_notifications", |table| {
            table.ulid("id").primary();
            table.string("user_id");
            table.json("data");
            table.timestamp("read_at").nullable();
            table.timestamp("created_at");

            table.index(["user_id", "created_at", "id"]);
        })
        .await
}
