//#region deployment/doctor/4
use laravel::db::Transaction;

/// The orders' member, whom an order's team looks up, and the categories' position, which
/// sorts their list.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("orders", |table| {
            table.index(["user_id"]);
        })
        .await?;
    tx.schema()
        .alter("categories", |table| {
            table.index(["position"]);
        })
        .await
}
//#endregion deployment/doctor/4
