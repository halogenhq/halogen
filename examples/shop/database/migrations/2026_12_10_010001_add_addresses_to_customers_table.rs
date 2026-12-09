use laravel::db::Transaction;

/// The addresses a customer ships to, as a JSON list.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("customers", |table| {
            table.json("addresses").nullable();
        })
        .await
}
