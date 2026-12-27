use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("dashboard_layouts", |table| {
            table.ulid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("panel");
            table.string("dashboard");
            table.json("widgets");
            table.timestamps();

            table.unique(["user_id", "panel", "dashboard"]);
        })
        .await
}
