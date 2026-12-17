use laravel::db::Connection;

// The schedule monitor creates its tables from the connection rather than a transaction, since MySQL commits a
// transaction at the first table that it creates.
pub async fn migrate(_connection: &Connection) -> laravel::Result<()> {
    crate::admin::operations::monitor().migrate().await
}
