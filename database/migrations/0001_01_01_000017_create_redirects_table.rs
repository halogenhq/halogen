use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("redirects", |table| {
            table.id();
            table
                .foreign_id("post_id")
                .nullable()
                .constrained()
                .cascade_on_delete();
            // A post's path is its slug, of up to 255 characters, after the deploy's prefix.
            table.string("from_path").length(512).unique();
            table.string("to_path").length(512).index();
            table.string("status").default("moved_permanently");
            table.timestamps();

            // A post's old links, and the list's default sort.
            table.index(["post_id"]);
            table.index(["created_at"]);
        })
        .await
}
