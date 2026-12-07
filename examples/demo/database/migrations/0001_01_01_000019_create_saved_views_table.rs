use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("saved_views", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("panel");
            table.string("resource");
            table.string("name");
            table.json("state");
            table.boolean("shared").default(false);
            table.boolean("is_default").default(false);
            table.timestamps();

            table.index(["user_id"]);
            table.index(["panel", "resource", "user_id"]);
        })
        .await
}
