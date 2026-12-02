use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("posts", |table| {
            table.boolean("comments_enabled").default(true);
            table.boolean("sponsored").default(false);
        })
        .await
}
