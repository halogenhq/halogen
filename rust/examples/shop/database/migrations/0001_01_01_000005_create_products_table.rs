//#region getting-started/tutorial/products-3
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.foreign_id("category_id").constrained();
            table.string("name");
            table.string("slug").unique();
            table.string("sku").length(32).unique();
            table.text("description").nullable();
            table.decimal("price", 10, 2);
            table.integer("stock").default(0);
            table.string("status").default("draft");
            table.boolean("featured").default(false);
            table.json("images").nullable();
            table.timestamps();

            table.index(["name"]);
        })
        .await
}
//#endregion getting-started/tutorial/products-3
