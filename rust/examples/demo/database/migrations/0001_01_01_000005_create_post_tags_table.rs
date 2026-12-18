use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("post_tags", |table| {
            table.id();
            table.foreign_id("publication_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("handle");
            table.timestamps();

            // Each title curates its own tags.
            table.unique(["publication_id", "name"]);
            table.unique(["publication_id", "handle"]);
        })
        .await
}
