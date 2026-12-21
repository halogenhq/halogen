//#region getting-started/tutorial-ship/3
use laravel::db::Transaction;

/// The indexes that `halogen:doctor` asks of the panel: the key of each relation, which
/// the counts, the filters and the items manager look records up by, and each column that
/// a list sorts by.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("orders", |table| {
            table.index(["customer_id"]);
            table.index(["total"]);
        })
        .await?;
    tx.schema()
        .alter("order_items", |table| {
            table.index(["order_id"]);
            table.index(["product_id"]);
        })
        .await?;
    tx.schema()
        .alter("products", |table| {
            table.index(["category_id"]);
            table.index(["price"]);
            table.index(["stock"]);
            table.index(["status"]);
        })
        .await?;
    tx.schema()
        .alter("customers", |table| {
            table.index(["country"]);
        })
        .await?;
    tx.schema()
        .alter("categories", |table| {
            table.index(["name"]);
        })
        .await
}
//#endregion getting-started/tutorial-ship/3
