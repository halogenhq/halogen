use laravel::db::Transaction;

/// The catalog's trash: a product deleted by mistake comes back, and the orders that hold
/// it keep it.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            table.soft_deletes();
        })
        .await
}
