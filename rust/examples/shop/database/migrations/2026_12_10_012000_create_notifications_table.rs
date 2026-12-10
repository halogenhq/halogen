use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("notifications", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.json("data");
            table.timestamp("read_at").nullable();
            table.timestamp("created_at");

            // The bell's pages, newest first, and its unread count.
            table.index(["user_id", "created_at", "id"]);
            table.index(["user_id", "read_at"]);
        })
        .await
}
