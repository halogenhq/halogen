use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("halogen_signatures", |table| {
            table.id();
            table.uuid_morphs("record");
            table.string("name");
            table.string("signer");
            table.string("method");
            table.text("statement").nullable();
            table.string("disk");
            table.string("path");
            table.string("collected_by").nullable();
            table.timestamp("signed_at");

            table.unique(["record_type", "record_id", "name"]);
        })
        .await
}
