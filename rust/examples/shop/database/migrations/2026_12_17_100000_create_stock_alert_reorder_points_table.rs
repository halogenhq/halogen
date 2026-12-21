//#region extending/build-a-plugin/reorder-points-table
use laravel::db::Transaction;

/// The Stock alerts plugin's own table: the reorder point of each product that has one.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stock_alert_reorder_points", |table| {
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.integer("reorder_below");

            table.primary(["product_id"]);
        })
        .await
}
//#endregion extending/build-a-plugin/reorder-points-table
