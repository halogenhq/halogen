use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("activity_log", |table| {
            table.json("origin").nullable();
        })
        .await
}
