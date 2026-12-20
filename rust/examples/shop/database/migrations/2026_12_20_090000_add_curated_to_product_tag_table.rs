use laravel::db::Transaction;

/// Whether the team chose a product's tag on its form, which the store lists first.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("product_tag", |table| {
            table.boolean("curated").default(false);
        })
        .await
}
