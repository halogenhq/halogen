use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stores", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.string("logo").nullable();
            table.timestamps();
        })
        .await
}
