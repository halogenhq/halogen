use laravel::db::Transaction;

/// When the support team answers, day by day, in the order of the week.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("settings", |table| {
            table.json("support_hours").default("[]");
        })
        .await
}
