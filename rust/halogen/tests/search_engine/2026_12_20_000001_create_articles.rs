use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("articles", |table| {
            table.id();
            table.big_integer("author_id");
            table.string("title");
            table.string("body");
        })
        .await
}
