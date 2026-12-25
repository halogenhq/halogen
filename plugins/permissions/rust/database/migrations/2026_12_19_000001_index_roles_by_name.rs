use laravel::db::Transaction;
use laravel::model::Model;
use spatie_permission::{GrantModel, PermissionConfig, TeamRole};

/// With Spatie's teams, the roles' unique index leads with the team, so the roles page, which sorts by name, gets an
/// index of the name.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if !laravel::config().get::<PermissionConfig>().is_some_and(|config| config.teams) {
        return Ok(());
    }
    tx.schema()
        .alter(TeamRole::META.table, |table| {
            table.index([TeamRole::NAME.name()]);
        })
        .await
}
