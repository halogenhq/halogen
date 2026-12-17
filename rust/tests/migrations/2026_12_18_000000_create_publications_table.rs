use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("publications", |table| {
            table.id();
            table.string("slug").unique();
            table.string("name");
        })
        .await
}
