//! An admin's "Impersonate" on the Staff list, which shows them the panel as a writer sees it, with a
//! banner that takes them back to their own session.

use app::admin::resources::StaffResource;
use app::models::{Role, User};
use halogen::action::ImpersonateAction;
use halogen::events::{ImpersonationStarted, ImpersonationStopped};
use halogen::testing::assert_security_event;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{forge, staff};

#[laravel::test]
async fn an_admin_sees_the_panel_as_a_writer_until_they_stop(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let writer = staff(Role::Author).await?;
    let events = event::fake();

    let run = app
        .halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ImpersonateAction>(writer.id, ())
        .acting_as_past_challenge(&admin)
        .header("x-inertia", "true")
        .await;
    run.assert_status(409);
    let link = run.impersonation_url();
    assert!(
        link.contains("/admin/impersonation/") && link.contains("signature="),
        "{link}"
    );

    let started = app.get(link.as_str()).acting_as_past_challenge(&admin).await;
    started.assert_redirect_to("/admin").assert_impersonated_by(&admin);
    assert_security_event::<ImpersonationStarted>(&events, |event| {
        event.actor == json!(admin.id) && event.impersonated == json!(writer.id)
    });

    // The session is the writer's now, with the banner that stops it.
    let page = app
        .get("/admin/forge")
        .with_cookies_from(&started)
        .await
        .assert_halogen();
    page.equals("auth.user.id", writer.id)
        .equals("auth.impersonation.stopUrl", "http://localhost/admin/impersonation");
    // A link that the writer's session opens again acts as nobody else.
    app.get(link.as_str())
        .with_cookies_from(&started)
        .await
        .assert_forbidden();

    let stopped = app.delete("/admin/impersonation").with_cookies_from(&started).await;
    stopped.assert_redirect_to("/admin").assert_not_impersonating();
    assert_security_event::<ImpersonationStopped>(&events, |event| {
        event.actor == json!(admin.id) && event.impersonated == json!(writer.id)
    });
    let page = app
        .get("/admin/forge")
        .with_cookies_from(&stopped)
        .await
        .assert_halogen();
    page.equals("auth.user.id", admin.id).missing("auth.impersonation");
    Ok(())
}

#[laravel::test]
async fn only_admins_impersonate_and_nobody_impersonates_an_admin(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let other_admin = staff(Role::Admin).await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;

    // An editor's rows offer no impersonation, an admin's own row and another admin's neither.
    app.halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<ImpersonateAction>(admin.id)
        .assert_record_action_hidden::<ImpersonateAction>(writer.id);
    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ImpersonateAction>(admin.id, ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    let list = app
        .halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen();
    list.assert_record_action_hidden::<ImpersonateAction>(admin.id)
        .assert_record_action_hidden::<ImpersonateAction>(other_admin.id)
        .assert_record_action_visible::<ImpersonateAction>(writer.id);
    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ImpersonateAction>(other_admin.id, ())
        .acting_as_past_challenge(&admin)
        .await
        .assert_forbidden();

    // An admin's link that an editor opens is refused, as is a stop without an impersonation.
    let run = app
        .halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ImpersonateAction>(writer.id, ())
        .acting_as_past_challenge(&admin)
        .header("x-inertia", "true")
        .await;
    let link = run.impersonation_url();
    app.get(link.as_str())
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    app.delete("/admin/impersonation")
        .acting_as_past_challenge(&writer)
        .await
        .assert_not_found();
    assert_eq!(User::find_or_fail(writer.id).await?.role, Role::Author);
    Ok(())
}
