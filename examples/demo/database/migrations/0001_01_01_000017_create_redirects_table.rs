use laravel::db::{AnyTransaction, Driver};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // A path tells case and accents apart, which MySQL's and MariaDB's default collations ignore.
    let exact = matches!(tx.driver(), Driver::MySql | Driver::MariaDb).then_some("utf8mb4_bin");
    tx.schema()
        .create("redirects", move |table| {
            table.id();
            table
                .foreign_id("post_id")
                .nullable()
                .constrained()
                .cascade_on_delete();
            // A post's path is its slug, of up to 255 characters, after the deploy's prefix.
            let from = table.string("from_path").length(512).unique();
            if let Some(collation) = exact {
                from.collation(collation);
            }
            let to = table.string("to_path").length(512).index();
            if let Some(collation) = exact {
                to.collation(collation);
            }
            table.string("status").default("moved_permanently");
            table.timestamps();

            // A post's old links, and the list's default sort.
            table.index(["post_id"]);
            table.index(["created_at"]);
        })
        .await
}
