use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("halogen_settings", |table| {
            table.id();
            table.string("name");
            // The key of the group's tenant, or "" for the application's group, since a unique index takes no NULL as
            // equal to another.
            table.string("tenant").default("");
            table.text("payload");
            table.big_integer("revision").default(0);
            table.timestamps();
            table.unique(["name", "tenant"]);
        })
        .await
}
