//! The panel's security trail: the events of logins, logouts, password resets and denials, which the
//! activity log records (P53), each with what it names and never a password.

use app::admin::resources::PostResource;
use app::models::{Role, User};
use halogen::events::{
    AuthorizationDenied, Lockout, LoggedIn, LoggedOut, LoginFailed, PasswordReset, PasswordResetRequested,
};
use halogen::testing::prelude::*;
use laravel::auth::ResetPasswordEmail;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{event, mail};

use crate::support::staff;

#[laravel::test]
async fn logins_and_logouts_are_security_events(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let editor = staff(Role::Editor).await?;
    let actor = json!(editor.id);
    let log_in = |password: &str| {
        app.post("/admin/login")
            .json(json!({ "email": editor.email, "password": password }))
            .with_ip([10, 0, 2, 1])
    };

    log_in("wrong").await.assert_unprocessable();
    assert_security_event::<LoginFailed>(&events, |event| {
        (event.panel.as_str(), event.login.as_str(), event.ip.as_str()) == ("/admin", &editor.email, "10.0.2.1")
    });
    let session = log_in("password").await;
    session.assert_redirect_to("/admin");
    assert_security_event::<LoggedIn>(&events, |event| event.actor == actor && event.ip == "10.0.2.1");

    app.post("/admin/logout")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/admin/login");
    assert_security_event::<LoggedOut>(&events, |event| event.panel == "/admin" && event.actor == actor);

    // The address's fifth failure, the first one's included, locks the next attempt out.
    for _ in 0..4 {
        log_in("wrong").await.assert_unprocessable();
    }
    log_in("password").await.assert_status(429);
    assert_security_event::<Lockout>(&events, |event| event.login == editor.email && event.ip == "10.0.2.1");
    events.assert_dispatched_times::<LoginFailed>(5);
    Ok(())
}

#[laravel::test]
async fn a_reset_link_request_and_a_reset_are_security_events(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let mail = mail::fake();
    let ada = create!(User::factory() { email: "ada@example.test" }).await?;

    app.post("/admin/forgot-password")
        .json(json!({ "email": "ada@example.test" }))
        .with_ip([10, 0, 3, 1])
        .await
        .assert_redirect();
    app.post("/admin/forgot-password")
        .json(json!({ "email": "nobody@example.test" }))
        .with_ip([10, 0, 3, 2])
        .await
        .assert_redirect();
    assert_security_event::<PasswordResetRequested>(&events, |event| {
        event.login == "ada@example.test" && event.ip == "10.0.3.1"
    });
    assert_security_event::<PasswordResetRequested>(&events, |event| event.login == "nobody@example.test");

    let token = mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone();
    app.post("/admin/reset-password")
        .json(json!({
            "email": "ada@example.test",
            "token": token,
            "password": "new-password",
            "password_confirmation": "new-password",
        }))
        .with_ip([10, 0, 3, 1])
        .await
        .assert_redirect_to("/admin/login");
    assert_security_event::<PasswordReset>(&events, |event| event.actor == json!(ada.id) && event.ip == "10.0.3.1");
    let logged = format!("{:?}", events.dispatched::<PasswordReset>());
    assert!(!logged.contains("new-password"), "{logged}");
    Ok(())
}

#[laravel::test]
async fn a_denied_request_is_a_security_event(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let viewer = staff(Role::Viewer).await?;

    app.halogen()
        .create::<PostResource>()
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    assert_security_event::<AuthorizationDenied>(&events, |event| {
        (event.panel.as_str(), event.method.as_str(), event.path.as_str()) == ("/admin", "GET", "/admin/posts/create")
            && event.actor == json!(viewer.id)
    });
    events.assert_dispatched_times::<AuthorizationDenied>(1);
    Ok(())
}
