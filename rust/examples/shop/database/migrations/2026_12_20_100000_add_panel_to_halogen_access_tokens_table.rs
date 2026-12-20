//#region upgrade/0-5/token-panel
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Halogen 0.4 issued every token for Shop's one panel, at `/admin`.
    tx.schema()
        .alter("halogen_access_tokens", |table| {
            table.string("panel").default("/admin");
        })
        .await
}
//#endregion upgrade/0-5/token-panel
