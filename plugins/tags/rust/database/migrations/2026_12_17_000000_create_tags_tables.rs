use laravel::db::Transaction;

/// Spatie's `tags` and `taggables` tables, which an application that already has them skips by naming this migration
/// as run.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    spatie_tags::migrate(tx).await
}
