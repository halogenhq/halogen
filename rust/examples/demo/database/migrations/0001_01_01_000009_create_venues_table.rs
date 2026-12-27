use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("venues", |table| {
            table.id();
            table.string("name");
            table.string("address");
            table.string("city");
            table.string("country_code").length(2);
            table.string("postal_code").nullable();
            table.string("phone").nullable();
            table.string("website").nullable();
            table.integer("capacity");
            table.json("amenities").default("[]");
            table.json("details").default("[]");
            table.json("photos").default("[]");
            table.double("latitude").nullable();
            table.double("longitude").nullable();
            table.timestamps();

            // The Venues list's sorts.
            table.index(["name"]);
            table.index(["city"]);
            table.index(["capacity"]);
        })
        .await
}
