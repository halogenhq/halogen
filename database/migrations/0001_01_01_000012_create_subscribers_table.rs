use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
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
            // A title's readers by the Status filter in the list's order, then by the list's other
            // sorts and filters.
            table.index(["publication_id", "status", "created_at"]);
            table.index(["publication_id", "created_at"]);
            table.index(["publication_id", "first_name"]);
            table.index(["publication_id", "last_name"]);
            table.index(["publication_id", "confirmed_at"]);
        })
        .await
}
