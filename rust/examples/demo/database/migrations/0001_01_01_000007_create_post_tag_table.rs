use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("post_tag", |table| {
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.foreign_id("tag_id").references("post_tags").cascade_on_delete();

            table.unique(["post_id", "tag_id"]);
            // A tag's posts, which the Tags list counts.
            table.index(["tag_id"]);
        })
        .await
}
