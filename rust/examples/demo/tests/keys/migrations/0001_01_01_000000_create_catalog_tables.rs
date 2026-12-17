use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("editors", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.string("email").unique();
            table.string("password");
            table.remember_token();
            table.boolean("is_active");
        })
        .await?;
    tx.schema()
        .create("imprints", |table| {
            table.uuid("id").primary();
            table.string("name");
        })
        .await?;
    tx.schema()
        .create("collections", |table| {
            table.uuid("id").primary();
            table.string("title");
        })
        .await?;
    tx.schema()
        .create("books", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("collection_id").constrained();
            table.string("title");
        })
        .await?;
    tx.schema()
        .create("genres", |table| {
            table.uuid("id").primary();
            table.string("name");
        })
        .await?;
    tx.schema()
        .create("collection_genre", |table| {
            table.foreign_uuid("collection_id").constrained();
            table.foreign_uuid("genre_id").constrained();
            table.primary(["collection_id", "genre_id"]);
        })
        .await
}
