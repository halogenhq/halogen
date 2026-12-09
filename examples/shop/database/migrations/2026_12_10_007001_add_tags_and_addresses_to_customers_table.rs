use laravel::db::Transaction;

/// The labels the team gives a customer and the addresses they ship to, as JSON lists.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("customers", |table| {
            table.json("tags").nullable();
            table.json("addresses").nullable();
        })
        .await
}
