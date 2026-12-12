use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.foreign_id("publication_id").constrained().cascade_on_delete();
            table
                .foreign_id("parent_id")
                .nullable()
                .references("categories")
                .null_on_delete();
            table.string("name");
            table.string("slug");
            table.string("color").length(7).nullable();
            table.integer("position").default(0);
            table.timestamps();

            // Each title files its posts under sections of its own, found by their slugs.
            table.unique(["publication_id", "slug"]);
            // A section's subsections, and a title's sections in the order that its editors keep and
            // by name, which the Categories list sorts by too.
            table.index(["parent_id"]);
            table.index(["publication_id", "position"]);
            table.index(["publication_id", "name"]);
        })
        .await
}
