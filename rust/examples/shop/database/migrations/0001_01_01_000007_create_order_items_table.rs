//#region getting-started/tutorial-orders/2
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("order_items", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").constrained();
            table.integer("quantity");
            table.decimal("unit_price", 10, 2);
            table.timestamps();
        })
        .await
}
//#endregion getting-started/tutorial-orders/2
