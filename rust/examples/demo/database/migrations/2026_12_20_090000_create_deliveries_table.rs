use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("deliveries", |table| {
            table.id();
            // The newsletter's provider reports each issue once, and again as its readers open it.
            table.foreign_id("issue_id").unique().constrained().cascade_on_delete();
            table.integer("delivered");
            table.integer("opened");
            table.integer("bounced");
            table.timestamps();
        })
        .await
}
