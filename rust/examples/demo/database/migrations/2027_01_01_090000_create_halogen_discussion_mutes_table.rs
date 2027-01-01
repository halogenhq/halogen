use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("halogen_discussion_mutes", |table| {
            table.ulid("id").primary();
            table.string("panel").length(64);
            table.foreign_id("user_id").constrained().cascade_on_delete();
            // None for a user who gets no email of the discussions.
            table
                .foreign_ulid("thread_id")
                .nullable()
                .references("halogen_discussion_messages")
                .cascade_on_delete();
            table.timestamp("created_at");

            table.unique(["user_id", "panel", "thread_id"]);
            table.index(["thread_id"]);
        })
        .await
}
