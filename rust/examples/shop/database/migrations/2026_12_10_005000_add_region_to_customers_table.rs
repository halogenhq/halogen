use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("customers", |table| {
            // The state, province or territory, for the countries whose addresses name
            // one.
            table.string("region").length(100).nullable();
        })
        .await
}
