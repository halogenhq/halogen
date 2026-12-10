use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("categories", |table| {
            table.string("color").length(32).nullable();
            table.string("image").nullable();
        })
        .await
}
