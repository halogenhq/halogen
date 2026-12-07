use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("comments", |table| {
            table.id();
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.string("author_name");
            table.string("author_email");
            table.text("body");
            table.string("status").default("pending");
            table.string("ip_address").length(45).nullable();
            table.timestamps();
            table.soft_deletes();

            // A post's comments, which the posts list counts and a post's delete removes.
            table.index(["post_id"]);
            // The queue's tabs by their default sort, and the Received filter and sort across them.
            table.index(["status", "created_at"]);
            table.index(["created_at"]);
            // The trash, which the Deleted records filter lists.
            table.index(["deleted_at"]);
        })
        .await
}
