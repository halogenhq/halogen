use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let exact = matches!(tx.driver(), Driver::MySql | Driver::MariaDb).then_some("utf8mb4_bin");
    tx.schema()
        .create("halogen_missing_pages", move |table| {
            table.id();
            let path = table.string("path").length(512).unique();
            if let Some(collation) = exact {
                path.collation(collation);
            }
            table.big_integer("hits").default(1);
            table.string("linked_from").length(512).nullable();
            table.boolean("has_own_link").default(false);
            table.timestamp("first_seen_at");
            table.timestamp("last_seen_at");
            table.timestamp("ignored_at").nullable();

            table.index(["last_seen_at"]);
        })
        .await
}
