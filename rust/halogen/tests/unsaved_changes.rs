//! The panel asks before a user leaves unsaved changes, unless its code says otherwise.

use halogen::testing::prelude::*;
use halogen::{Panel, any_user};
use laravel::testing::prelude::*;

pub mod support;

use support::User;
use support::renderer::Fixture;

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>).renderer::<Fixture>()
}

fn asking() -> Application {
    support::create(panel())
}

fn without_asking() -> Application {
    support::create(panel().without_unsaved_changes_alerts())
}

#[laravel::test(app = asking)]
async fn a_panel_asks_before_unsaved_changes_are_lost(app: Application) {
    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_halogen()
        .missing("panel.withoutUnsavedChangesAlerts");
}

#[laravel::test(app = without_asking)]
async fn a_panel_may_let_unsaved_changes_go(app: Application) {
    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_halogen()
        .equals("panel.withoutUnsavedChangesAlerts", true);
}
