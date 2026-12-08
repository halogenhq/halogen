use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("publications", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.string("tagline").nullable();
            table.string("logo").nullable();
            table.string("color").length(7).nullable();
            table.timestamps();
        })
        .await
}
