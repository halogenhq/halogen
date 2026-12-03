//! `RegenerateApiToken`, which an admin confirms before a departing writer's token stops working.

use app::admin::actions::RegenerateApiToken;
use app::admin::resources::StaffResource;
use app::models::{Role, User};
use halogen::Status;
use halogen::events::ActionRan;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::staff;

#[laravel::test]
async fn an_admin_regenerates_a_staff_members_api_token(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    let leaving = create!(User::factory().contributor() { api_token: "tok_old" }).await?;

    app.halogen()
        .index::<StaffResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("resource.table.recordActions.0.group.2.name", "regenerate-api-token")
        .equals("resource.table.recordActions.0.group.2.requiresConfirmation", true)
        .equals(
            "resource.table.recordActions.0.group.2.modalDescription",
            "Apps that use the current token stop working.",
        )
        .missing("resource.table.recordActions.0.group.2.schema")
        .assert_record_action_visible::<RegenerateApiToken>(leaving.id);

    let events = event::fake();
    app.halogen()
        .call_action::<StaffResource, RegenerateApiToken>(leaving.id, ())
        .acting_as(&admin)
        .from("/admin/staff")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "API token regenerated.");
    let token = User::find_or_fail(leaving.id).await?.api_token.expect("a new token");
    assert_ne!(token, "tok_old");
    assert_eq!(token.len(), 40);
    assert_write_event::<ActionRan>(&events, |event| {
        event.resource == "staff" && event.action == "regenerate-api-token" && event.key == json!(leaving.id)
    });
    Ok(())
}

#[laravel::test]
async fn only_admins_regenerate_api_tokens(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let writer = create!(User::factory().author() { api_token: "tok_kept" }).await?;

    app.halogen()
        .index::<StaffResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<RegenerateApiToken>(writer.id);
    app.halogen()
        .call_action::<StaffResource, RegenerateApiToken>(writer.id, ())
        .acting_as(&editor)
        .await
        .assert_forbidden();
    assert_eq!(
        User::find_or_fail(writer.id).await?.api_token.as_deref(),
        Some("tok_kept")
    );
    Ok(())
}
