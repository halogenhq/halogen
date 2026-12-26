//! A colleague's role, which an admin changes with the record's "Change role" action once they
//! confirmed it's them on the confirm page, with their authenticator app's code, since every
//! admin has a second factor. The edit form shows the role without changing it.

use app::admin::actions::{ChangeRole, ChangeRoleInput};
use app::admin::resources::StaffResource;
use app::models::{Role, User};
use halogen::events::{PasswordConfirmationFailed, PasswordConfirmed};
use halogen::testing::prelude::*;
use halogen::testing::{app_authentication_code, assert_security_event};
use laravel::event;
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{forge, staff};

const CONFIRM: &str = "/admin/confirm-password";

fn to(role: Role) -> ChangeRoleInput {
    ChangeRoleInput { role }
}

#[laravel::test]
async fn a_role_change_waits_for_the_admin_to_confirm_it_is_them_then_resumes(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let writer = staff(Role::Author).await?;
    let events = event::fake();
    let resumed = format!("/admin/forge/staff?search=An&action=change-role&record={}", writer.id);

    // Without a recent confirmation the run changes nothing, and the visit goes to the confirm page.
    let run = app
        .halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ChangeRole>(writer.id, to(Role::Editor))
        .acting_as_past_challenge(&admin)
        .header("x-inertia", "true")
        .header("referer", "http://localhost/admin/forge/staff?search=An")
        .await;
    run.assert_status(303).assert_redirect_to(CONFIRM);
    assert_eq!(User::find_or_fail(writer.id).await?.role, Role::Author);

    // The admin has an authenticator app, so the page asks for its code, and "Cancel" leads back to the list.
    let page = app
        .get(CONFIRM)
        .acting_as(&admin)
        .with_cookies_from(&run)
        .await
        .assert_halogen();
    page.equals("provider", "app")
        .equals("providers.0.id", "app")
        .equals("cancelUrl", format!("http://localhost{resumed}"));

    let wrong = app
        .post(CONFIRM)
        .acting_as(&admin)
        .with_cookies_from(&run)
        .json(json!({ "provider": "app", "code": "000000" }))
        .await;
    wrong.assert_unprocessable().assert_invalid(&["code"]);
    assert_security_event::<PasswordConfirmationFailed>(&events, |event| event.actor == json!(admin.id));

    // Once it passes, the visit resumes on the list with the action's modal open on the writer again.
    let confirmed = app
        .post(CONFIRM)
        .acting_as(&admin)
        .with_cookies_from(&run)
        .form([("provider", "app"), ("code", &app_authentication_code(&admin))])
        .await;
    confirmed.assert_redirect_to(&resumed);
    assert_security_event::<PasswordConfirmed>(&events, |event| event.actor == json!(admin.id));

    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ChangeRole>(writer.id, to(Role::Editor))
        .acting_as(&admin)
        .with_cookies_from(&confirmed)
        .header("referer", "http://localhost/admin/forge/staff?search=An")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(halogen::Status::Success, "Role changed");
    assert_eq!(User::find_or_fail(writer.id).await?.role, Role::Editor);
    Ok(())
}

#[laravel::test]
async fn a_confirmation_lasts_three_hours_and_belongs_to_its_user(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    app.freeze_time();
    let admin = staff(Role::Admin).await?;
    let writer = staff(Role::Author).await?;

    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ChangeRole>(writer.id, to(Role::Editor))
        .acting_as_past_challenge(&admin)
        .with_password_confirmed(&admin)
        .header("x-inertia", "true")
        .await
        .assert_redirect();
    assert_eq!(User::find_or_fail(writer.id).await?.role, Role::Editor);

    // Another admin's session confirmed someone else, which counts for nobody but them.
    let other = staff(Role::Admin).await?;
    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ChangeRole>(writer.id, to(Role::Author))
        .acting_as_past_challenge(&other)
        .with_password_confirmed(&admin)
        .header("x-inertia", "true")
        .await
        .assert_redirect_to(CONFIRM);

    // Past the panel's three hours, the admin confirms again; a request that expects JSON gets a 423.
    let confirmed = app
        .halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ChangeRole>(writer.id, to(Role::Author))
        .acting_as_past_challenge(&admin)
        .with_password_confirmed(&admin);
    app.travel(3.hours().seconds(1));
    confirmed.await.assert_status(423);
    assert_eq!(User::find_or_fail(writer.id).await?.role, Role::Editor);
    Ok(())
}

#[laravel::test]
async fn only_admins_change_a_role_and_never_their_own(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;

    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ChangeRole>(admin.id, to(Role::Editor))
        .acting_as_past_challenge(&admin)
        .with_password_confirmed(&admin)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ChangeRole>(writer.id, to(Role::Editor))
        .acting_as_past_challenge(&editor)
        .with_password_confirmed(&editor)
        .await
        .assert_forbidden();
    assert_eq!(
        (
            User::find_or_fail(admin.id).await?.role,
            User::find_or_fail(writer.id).await?.role
        ),
        (Role::Admin, Role::Author)
    );
    Ok(())
}

#[laravel::test]
async fn the_edit_form_shows_the_role_without_changing_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let writer =
        create!(User::factory().has(User::publications, &forge).author() { name: "Ann", email: "ann@example.com" })
            .await?;

    app.halogen()
        .tenant(&forge)
        .edit::<StaffResource>(writer.id)
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .resource::<StaffResource>()
        .assert_form_field_disabled(User::role)
        .equals("record.role", "author");
    app.halogen()
        .tenant(&forge)
        .update::<StaffResource>(
            writer.id,
            FormData::new()
                .set(User::name, "Ann Pham")
                .set(User::email, "ann@example.com")
                .set(User::role, Role::Admin),
        )
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect_to(format!("/admin/forge/staff/{}/edit", writer.id));
    let saved = User::find_or_fail(writer.id).await?;
    assert_eq!((saved.name.as_str(), saved.role), ("Ann Pham", Role::Author));
    Ok(())
}
