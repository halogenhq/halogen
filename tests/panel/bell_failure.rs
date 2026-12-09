//! A failing notifications store (P13): it is reported and hides the bell, and every page of the
//! panel renders as it would without it.

use app::models::Role;
use halogen::testing::prelude::*;
use laravel::db::QueryError;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::ActingAsStaff;
use crate::support::{fail_notifications_store, staff};

#[laravel::test]
async fn a_failing_store_is_reported_and_hides_the_bell(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    fail_notifications_store().await?;

    let response = app.get("/admin/forge/posts").acting_as_staff(&editor).await;
    response.assert_ok().assert_reported::<QueryError>();
    let page = response.assert_halogen();
    page.equals("unreadDatabaseNotificationsCount", Value::Null)
        .has("resource.table.columns")
        .has("panel.databaseNotifications");

    // The bell's poll asks for the count alone, and the store's failure answers it the same way.
    let poll = page.reload_only(&["unreadDatabaseNotificationsCount"]).await;
    poll.equals("unreadDatabaseNotificationsCount", Value::Null);
    Ok(())
}
