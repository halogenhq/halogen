use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("halogen_discussion_messages", |table| {
            table.ulid("id").primary();
            table.string("panel");
            table.string("context_type");
            table.string("context_key");
            table.ulid("parent_id").nullable();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.text("body");
            table.json("mentions");
            table.timestamp("edited_at").nullable();
            table.timestamp("deleted_at").nullable();
            table.timestamp("created_at");

            table.index(["panel", "context_type", "context_key", "id"]);
            table.index(["parent_id"]);
        })
        .await
}
