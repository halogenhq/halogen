use laravel::db::Transaction;

// The Author column's sort reads a title's posts with their writers' keys from the index alone. The key comes last, since
// only InnoDB and SQLite add it themselves.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("posts", |table| {
            table.index(["publication_id", "user_id", "id"]);
        })
        .await
}
