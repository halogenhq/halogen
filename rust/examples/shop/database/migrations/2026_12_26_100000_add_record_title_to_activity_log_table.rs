//#region upgrade/0-8/record-title
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("activity_log", |table| {
            table.text("record_title").nullable();
        })
        .await
}
//#endregion upgrade/0-8/record-title
