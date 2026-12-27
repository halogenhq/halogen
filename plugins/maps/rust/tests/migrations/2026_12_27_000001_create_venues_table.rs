use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("venues", |table| {
            table.id();
            table.string("name");
            table.double("latitude").nullable();
            table.double("longitude").nullable();
            table.decimal("gate_latitude", 10, 6).nullable();
            table.decimal("gate_longitude", 10, 6).nullable();
        })
        .await
}
