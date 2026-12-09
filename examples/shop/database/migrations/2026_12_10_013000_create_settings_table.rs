use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("settings", |table| {
            table.id();
            table.string("store_name");
            table.string("support_email");
            table.decimal("free_shipping_threshold", 10, 2).nullable();
            table.timestamps();
        })
        .await
}
