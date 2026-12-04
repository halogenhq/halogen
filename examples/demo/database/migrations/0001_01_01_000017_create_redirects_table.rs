use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("redirects", |table| {
            table.id();
            table
                .foreign_id("post_id")
                .nullable()
                .constrained()
                .cascade_on_delete();
            table.string("from_path").unique();
            table.string("to_path").index();
            table.string("status").default("moved_permanently");
            table.timestamps();
        })
        .await
}
