use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("customers", |table| {
            table.date("birthday").nullable();
            table.json("newsletters").nullable();
            table.integer("discount").default(0);
        })
        .await
}
