use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.string("number");
            table.string("customer");
            table.string("email").nullable();
            table.string("locale").nullable();
            table.big_integer("total");
        })
        .await
}
