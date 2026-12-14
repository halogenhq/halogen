use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("customers", |table| {
            // When a customer was deleted, which keeps them in the trash, with their
            // orders.
            table.soft_deletes();
        })
        .await
}
