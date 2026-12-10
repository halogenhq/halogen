use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("product_tag", |table| {
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.foreign_id("tag_id").constrained().cascade_on_delete();

            table.unique(["product_id", "tag_id"]);
            // A tag's products, which the Tags list counts.
            table.index(["tag_id"]);
        })
        .await
}
