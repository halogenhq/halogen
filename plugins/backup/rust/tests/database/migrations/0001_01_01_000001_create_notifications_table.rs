use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("notifications", |table| {
            table.ulid("id").primary();
            table.big_integer("user_id");
            table.json("data");
            table.timestamp("read_at").nullable();
            table.timestamp("created_at");

            table.index(["user_id", "created_at", "id"]);
        })
        .await
}
