//! An admin's "Impersonate" on the Staff list, which shows them the panel as a writer sees it, with a
//! banner that takes them back to their own session.

use app::admin::resources::{PostResource, StaffResource};
use app::models::{Post, Role, User};
use halogen::action::ImpersonateAction;
use halogen::events::{ImpersonationStarted, ImpersonationStopped, Origin};
use halogen::testing::prelude::*;
use halogen::testing::{ActivityEvent, assert_security_event};
use laravel::event;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{draft, edit_of, forge, staff};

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

/// The link that `admin`'s "Impersonate" on `writer`'s row leads to.
async fn link(app: &Application, admin: &User, writer: &User) -> laravel::Result<String> {
    let run = app
        .halogen()
        .tenant(&forge().await?)
        .call_action::<StaffResource, ImpersonateAction>(writer.id, ())
        .acting_as_past_challenge(admin)
        .header("x-inertia", "true")
        .await;
    Ok(run.impersonation_url())
}

/// `writer`'s session, which `admin` acts in.
async fn impersonate(app: &Application, admin: &User, writer: &User) -> laravel::Result<TestResponse> {
    let started = app
        .get(link(app, admin, writer).await?.as_str())
        .acting_as_past_challenge(admin)
        .await;
    started.assert_redirect_to("/admin").assert_impersonated_by(admin);
    Ok(started)
}

#[laravel::test]
async fn what_an_admin_writes_as_a_writer_names_them_both(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (admin, writer) = (staff(Role::Admin).await?, staff(Role::Author).await?);
    let post = draft(&writer, "Notes on borrowing").await?;
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Notes on lending"))
        .acting_as_past_challenge(&writer)
        .impersonated_by(&admin)
        .await
        .assert_redirect();
    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<PostResource>(&post.id, |entry| {
            entry.event == ActivityEvent::Updated
                && entry.actor.as_ref().is_some_and(|actor| actor.id == writer.id)
                && entry.origin
                    == Origin::Impersonation {
                        impersonator: json!(admin.id),
                    }
        })
        .await;

    let timeline = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .reload_only(&["activity"])
        .await;
    let updated = timeline
        .prop("activity.data")
        .and_then(Value::as_array)
        .and_then(|entries| entries.iter().find(|entry| entry["event"] == "updated"))
        .expect("the timeline holds the change");
    assert_eq!(updated["actor"]["id"], json!(writer.id));
    assert_eq!(
        updated["origin"],
        json!({ "kind": "impersonation", "impersonator": format!("{} (Admin)", admin.name) })
    );
    Ok(())
}

#[laravel::test]
async fn an_impersonation_ends_with_its_admins_own_sessions(app: Application) -> laravel::Result<()> {
    let writer = staff(Role::Author).await?;

    let mut admin = staff(Role::Admin).await?;
    let started = impersonate(&app, &admin, &writer).await?;
    admin.update().password("another-password").await?;
    app.get("/admin/forge")
        .with_cookies_from(&started)
        .await
        .assert_redirect_to("/admin/login")
        .assert_guest();

    let mut admin = staff(Role::Admin).await?;
    let started = impersonate(&app, &admin, &writer).await?;
    admin.update().role(Role::Viewer).await?;
    let stopped = app.delete("/admin/impersonation").with_cookies_from(&started).await;
    stopped.assert_guest();
    Ok(())
}

#[laravel::test]
async fn an_impersonation_that_an_earlier_release_started_logs_out(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    let writer = staff(Role::Author).await?;
    app.delete("/admin/impersonation")
        .acting_as(&writer)
        .with_session(json!({ "halogen.impersonator": admin.id }))
        .await
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn an_impersonation_link_works_for_the_admin_who_asked_for_it(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    let other = staff(Role::Admin).await?;
    let writer = staff(Role::Author).await?;
    let link = link(&app, &admin, &writer).await?;
    app.get(link.as_str())
        .acting_as_past_challenge(&other)
        .await
        .assert_forbidden();
    app.get(link.as_str())
        .acting_as_past_challenge(&admin)
        .await
        .assert_impersonated_by(&admin);
    Ok(())
}

#[laravel::test]
async fn an_impersonation_stops_for_the_user_acted_as_alone(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    let writer = staff(Role::Author).await?;
    let started = impersonate(&app, &admin, &writer).await?;

    // The session went on as another user, whom nobody acts as.
    let colleague = staff(Role::Author).await?;
    app.delete("/admin/impersonation")
        .with_cookies_from(&started)
        .acting_as(&colleague)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn an_impersonation_keeps_the_second_factor_that_its_admin_passed(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    let mut writer = staff(Role::Author).await?;
    writer.update().has_email_authentication(true).await?;
    let started = impersonate(&app, &admin, &writer).await?;
    app.get("/admin/forge").with_cookies_from(&started).await.assert_ok();
    let stopped = app.delete("/admin/impersonation").with_cookies_from(&started).await;
    // The admin panel asks its admins for one too, which this one passed.
    app.get("/admin/forge").with_cookies_from(&stopped).await.assert_ok();
    Ok(())
}
