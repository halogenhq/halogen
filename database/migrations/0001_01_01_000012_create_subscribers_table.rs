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
            // The Status filter by the list's sort, then the list's other sorts and filters.
            table.index(["status", "created_at"]);
            table.index(["created_at"]);
            table.index(["first_name"]);
            table.index(["last_name"]);
            table.index(["confirmed_at"]);
        })
        .await
}
