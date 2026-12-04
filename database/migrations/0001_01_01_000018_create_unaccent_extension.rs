use laravel::db::{AnyTransaction, Driver};

/// The panel's search ignores accents on Postgres through `unaccent`. MySQL, MariaDB and SQLite need
/// no extension for it.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if tx.driver() == Driver::Postgres {
        tx.query("CREATE EXTENSION IF NOT EXISTS unaccent").statement().await?;
    }
    Ok(())
}
