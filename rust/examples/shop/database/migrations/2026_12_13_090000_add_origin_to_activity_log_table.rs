//#region upgrade/0-3/33
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("activity_log", |table| {
            table.json("origin").nullable();
        })
        .await
}
//#endregion upgrade/0-3/33
