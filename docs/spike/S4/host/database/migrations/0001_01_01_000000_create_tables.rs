use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.string("password");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("posts", |table| {
            table.id();
            table.string("title");
            table.string("slug");
            table.text("body").nullable();
            table.boolean("published").default(false);
            table.timestamp("published_at").nullable();
            table.timestamps();
        })
        .await
}
