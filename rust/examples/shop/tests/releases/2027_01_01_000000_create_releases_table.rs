use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("releases", |table| {
            table.id();
            table.string("name");
            table.string("version");
            table.big_integer("lock_version").default(0);
        })
        .await
}
