use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            table.decimal("sale_price", 10, 2).nullable();
            table.timestamp("sale_starts_at").nullable();
            table.timestamp("sale_ends_at").nullable();
            table.string("manual").nullable();
            table.string("manual_name").nullable();
        })
        .await
}
