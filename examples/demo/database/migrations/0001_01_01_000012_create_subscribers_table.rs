use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subscribers", |table| {
            table.id();
            table.string("email").unique();
            table.string("first_name");
            table.string("last_name").nullable();
            table.string("status").default("pending");
            table.json("interests").default("[]");
            table.string("locale").length(5).default("en");
            table.string("source").default("website");
            table.timestamp("confirmed_at").nullable();
            table.timestamps();

            table.index(["status", "created_at"]);
        })
        .await
}
