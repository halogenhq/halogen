use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shipments", |table| {
            table.id();
            table.string("destination");
        })
        .await?;
    tx.schema()
        .create("parcels", |table| {
            table.id();
            table.foreign_id("shipment_id").constrained();
            table.string("label");
            table.integer("position").default(0);
        })
        .await?;
    tx.schema()
        .create("lines", |table| {
            table.id();
            table.foreign_id("parcel_id").constrained();
            table.string("product");
            table.integer("position").default(0);
        })
        .await
}
