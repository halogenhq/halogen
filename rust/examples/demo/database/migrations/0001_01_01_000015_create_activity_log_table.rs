use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("activity_log", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.string("panel");
            table.string("resource").nullable();
            table.string("record_key").nullable();
            table.text("record_title").nullable();
            table.string("event");
            table.string("batch").nullable();
            table.string("tenant").nullable();
            table.json("origin").nullable();
            table.json("changes");
            table.string("restored_from").nullable();
            table.timestamp("created_at");

            table.index(["panel", "resource", "record_key", "created_at"]);
            table.index(["user_id", "created_at"]);
            table.index(["batch"]);
        })
        .await
}
