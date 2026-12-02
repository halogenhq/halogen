use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("announcements", |table| {
            table.id();
            table.string("title");
            table.string("audience").default("everyone");
            table.string("team").nullable();
            table.boolean("pinned").default(false);
            table.timestamp("pinned_until").nullable();
            table.timestamps();
        })
        .await
}
