use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("locale").length(35).nullable();
            table.string("timezone").length(64).nullable();
        })
        .await
}
