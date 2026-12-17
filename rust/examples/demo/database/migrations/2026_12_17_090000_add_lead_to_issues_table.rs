use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("issues", |table| {
            // The post or the meetup that the issue leads with.
            table.nullable_morphs("lead");
        })
        .await
}
