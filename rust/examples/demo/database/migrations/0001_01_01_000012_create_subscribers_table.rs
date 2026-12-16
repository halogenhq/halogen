use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subscribers", |table| {
            table.id();
            table.foreign_id("publication_id").constrained().cascade_on_delete();
            table.string("email");
            table.string("first_name");
            table.string("last_name").nullable();
            table.string("status").default("pending");
            table.json("interests").default("[]");
            table.string("locale").length(5).default("en");
            table.string("source").default("website");
            table.timestamp("confirmed_at").nullable();
            table.timestamps();

            // A reader subscribes to each title's newsletter apart.
            table.unique(["publication_id", "email"]);
            // A title's readers of one status in the order that the list opens in, and by the day on
            // which they subscribed, then by the list's other sorts and filters.
            table.index(["publication_id", "status", "id"]);
            table.index(["publication_id", "status", "created_at"]);
            table.index(["publication_id", "created_at"]);
            table.index(["publication_id", "last_name"]);
            table.index(["publication_id", "confirmed_at"]);
        })
        .await?;

    // The sort by name, which ignores case: in the columns' own collation except on SQLite.
    tx.query(match tx.driver() {
        Driver::Sqlite => {
            "CREATE INDEX subscribers_publication_id_first_name_email_id_index \
             ON subscribers (publication_id, first_name COLLATE NOCASE, email COLLATE NOCASE, id)"
        }
        _ => {
            "CREATE INDEX subscribers_publication_id_first_name_email_id_index \
             ON subscribers (publication_id, first_name, email, id)"
        }
    })
    .statement()
    .await
    .map(drop)
}
