use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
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
            table.json("details").default("{}");
            table.json("photos").default("[]");
            table.json("location").nullable();
            table.timestamps();

            // The Venues list's sorts.
            table.index(["name"]);
            table.index(["city"]);
            table.index(["capacity"]);
        })
        .await
}
