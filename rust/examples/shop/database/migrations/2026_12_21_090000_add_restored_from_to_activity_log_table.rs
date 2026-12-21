//#region upgrade/0-5/restored-from
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("activity_log", |table| {
            table.string("restored_from").nullable();
        })
        .await
}
//#endregion upgrade/0-5/restored-from
