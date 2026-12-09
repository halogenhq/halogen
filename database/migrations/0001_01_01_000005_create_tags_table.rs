use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tags", |table| {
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
