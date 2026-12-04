use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("category_user", |table| {
            table.foreign_id("category_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();

            table.unique(["category_id", "user_id"]);
            // A staff member's beats.
            table.index(["user_id"]);
        })
        .await
}
