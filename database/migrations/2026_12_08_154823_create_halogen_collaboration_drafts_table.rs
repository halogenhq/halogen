use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("halogen_collaboration_drafts", |table| {
            table.ulid("id").primary();
            table.string("panel");
            table.string("resource");
            table.string("record_key");
            table.string("field");
            table.binary("state");
            table.big_integer("version");
            table.timestamps();

            table.unique(["panel", "resource", "record_key", "field"]);
            table.index(["panel", "updated_at"]);
        })
        .await
}
