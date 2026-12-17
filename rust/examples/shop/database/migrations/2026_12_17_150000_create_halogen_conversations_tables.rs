use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("halogen_conversations", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("panel");
            table.text("title");
            table.ulid("running_message_id").nullable();
            table.timestamp("last_message_at");
            table.timestamps();

            table.index(["user_id", "panel", "last_message_at"]);
            table.index(["panel", "last_message_at"]);
        })
        .await?;
    tx.schema()
        .create("halogen_conversation_messages", |table| {
            table.ulid("id").primary();
            table
                .foreign_ulid("conversation_id")
                .references("halogen_conversations")
                .cascade_on_delete();
            table.integer("position");
            table.string("role").length(16);
            table.string("status").length(32);
            table.medium_text("parts");
            table.medium_text("steps");
            table.integer("input_tokens").default(0);
            table.integer("output_tokens").default(0);
            table.timestamps();

            table.unique(["conversation_id", "position"]);
        })
        .await?;
    tx.schema()
        .create("halogen_conversation_tokens", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.integer("tokens");
            table.timestamp("created_at");

            table.index(["user_id", "created_at"]);
        })
        .await?;
    tx.schema()
        .create("halogen_screens", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("panel");
            table.string("title");
            table.medium_text("screen");
            table.boolean("shared").default(false);
            table.boolean("pinned").default(false);
            table.timestamps();

            table.index(["panel", "user_id"]);
            table.index(["panel", "shared"]);
        })
        .await
}
