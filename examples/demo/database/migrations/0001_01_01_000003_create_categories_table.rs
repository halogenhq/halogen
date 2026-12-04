use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table
                .foreign_id("parent_id")
                .nullable()
                .references("categories")
                .null_on_delete();
            table.string("name");
            table.string("slug").unique();
            table.string("color").length(7).nullable();
            table.timestamps();

            // A section's subsections, and the Categories list's sort.
            table.index(["parent_id"]);
            table.index(["name"]);
        })
        .await
}
