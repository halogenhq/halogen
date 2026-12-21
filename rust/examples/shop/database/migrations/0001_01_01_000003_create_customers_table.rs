//#region getting-started/tutorial-orders/customers-1
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("customers", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.string("phone").length(32).nullable();
            table.string("country").length(100);
            table.timestamps();

            // The list's sort by name, and the dashboard's new customers.
            table.index(["name"]);
            table.index(["created_at"]);
        })
        .await
}
//#endregion getting-started/tutorial-orders/customers-1
