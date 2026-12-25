use laravel::db::Transaction;

/// Spatie's tables of roles, permissions and their assignments, with a team column when Spatie's teams are on, which
/// an application that already has them skips by naming this migration as run.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    spatie_permission::migrate(tx).await
}
