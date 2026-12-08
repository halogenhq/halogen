use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("publication_user", |table| {
            table.foreign_id("publication_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();

            table.unique(["publication_id", "user_id"]);
            // A staff member's titles, which the tenant menu lists.
            table.index(["user_id"]);
        })
        .await
}
