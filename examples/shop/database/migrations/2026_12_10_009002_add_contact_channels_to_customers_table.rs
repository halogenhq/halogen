use laravel::db::Transaction;

/// How a customer agreed to be contacted about their orders.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("customers", |table| {
            table.json("contact_channels").nullable();
        })
        .await
}
