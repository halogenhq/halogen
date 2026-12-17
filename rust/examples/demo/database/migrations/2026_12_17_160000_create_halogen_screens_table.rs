use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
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
