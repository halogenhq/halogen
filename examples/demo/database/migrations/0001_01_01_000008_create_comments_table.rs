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

            table.index(["status", "created_at"]);
        })
        .await
}
