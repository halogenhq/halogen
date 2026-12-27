use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("halogen_discussion_messages", |table| {
            table.ulid("id").primary();
            // MySQL and MariaDB index a key of 3072 bytes and name an index in 64 characters at most.
            table.string("panel").length(64);
            table.string("context_type").length(128);
            table.string("context_key");
            table.ulid("parent_id").nullable();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.text("body");
            table.json("mentions");
            // Of the assistant's answers alone.
            table.ulid("answers_id").nullable();
            table.string("answer_status").length(16).nullable();
            table.json("answer_read").nullable();
            table.timestamp("edited_at").nullable();
            table.timestamp("deleted_at").nullable();
            table.timestamp("created_at");

            table
                .index(["panel", "context_type", "context_key", "id"])
                .name("halogen_discussion_messages_context_index");
            table.index(["parent_id"]);
        })
        .await
}
