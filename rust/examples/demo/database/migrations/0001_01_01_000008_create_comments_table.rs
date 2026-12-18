use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let is_postgres = tx.driver() == Driver::Postgres;
    tx.schema()
        .create("comments", |table| {
            table.id();
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.string("author_name");
            table.string("author_email");
            table.text("body");
            // MySQL costs an index by the lengths that its columns declare.
            table.string("status").length(20).default("pending");
            table.string("ip_address").length(45).nullable();
            table.big_integer("lock_version").default(0);
            table.timestamps();
            table.soft_deletes();

            // A post's comments, which the posts list counts and a post's delete removes.
            table.index(["post_id"]);
            // The queue's tabs by their default sort, with the post that each count asks for its title.
            if !is_postgres {
                table.index(["status", "deleted_at", "created_at", "id", "post_id"]);
            }
            // The Received filter and sort across the tabs.
            table.index(["created_at"]);
            // The trash, which the Deleted records filter lists.
            table.index(["deleted_at"]);
        })
        .await?;

    // Postgres reads the queue in order from an index of the comments outside the trash alone.
    if is_postgres {
        tx.query(
            "CREATE INDEX comments_status_created_at_id_index \
             ON comments (status, created_at, id) INCLUDE (post_id) WHERE deleted_at IS NULL",
        )
        .statement()
        .await?;
    }
    Ok(())
}
