use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // A path tells case and accents apart, which MySQL's and MariaDB's default collations ignore.
    let exact = matches!(tx.driver(), Driver::MySql | Driver::MariaDb).then_some("utf8mb4_bin");
    tx.schema()
        .create("halogen_redirects", move |table| {
            table.id();
            // The morph name and the key of the record whose old address it is, or null for one added by hand.
            table.string("owner_type").nullable();
            table.string("owner_id").nullable();
            let from = table.string("from_path").length(512).unique();
            if let Some(collation) = exact {
                from.collation(collation);
            }
            let to = table.text("to_path");
            if let Some(collation) = exact {
                to.collation(collation);
            }
            table.string("status").default("permanent");
            table.big_integer("hits").default(0);
            table.timestamp("last_hit_at").nullable();
            table.timestamps();

            table.index(["owner_type", "owner_id"]);
            table.index(["created_at"]);
        })
        .await
}
