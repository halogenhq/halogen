use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_entries", |table| {
            table.id();
            table.string("event");
            table.string("panel");
            table.string("resource");
            table.string("record_key");
            table.string("actor").nullable();
            table.json("changes");
            table.timestamps();
        })
        .await
}
