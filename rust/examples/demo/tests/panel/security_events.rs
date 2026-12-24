//! The panel's security trail: the events of logins, logouts, password resets and denials, each with what it names
//! and never a password, and the warning that follows a password guessed at the panel's login or the website's.

use app::admin::actions::{Publish, PublishInput};
use app::admin::resources::PostResource;
use app::models::{Post, Role, User};
use halogen::Notification;
use halogen::events::{
    AuthorizationDenied, Lockout, LoggedIn, LoggedOut, LoginFailed, PasswordReset, PasswordResetRequested,
};
use halogen::testing::prelude::*;
use halogen::testing::{app_authentication_code, assert_security_event};
use laravel::auth::ResetPasswordEmail;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{event, mail, notification};

use crate::support::{draft, forge, new_post, staff};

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
    // The second factor logs the editor in.
    let login = log_in("password").await;
    login.assert_redirect_to("/admin/multi-factor-authentication/challenge");
    let session = app
        .post("/admin/multi-factor-authentication/challenge")
        .with_cookies_from(&login)
        .json(json!({ "provider": "app", "code": app_authentication_code(&editor) }))
        .await;
    session.assert_redirect_to("/admin");
    assert_security_event::<LoggedIn>(&events, |event| event.actor == actor);

    app.post("/admin/logout")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/admin/login");
    assert_security_event::<LoggedOut>(&events, |event| event.panel == "/admin" && event.actor == actor);

    // The address's fifth failure, the first one's included, locks the next attempt out.
    for _ in 0..4 {
        log_in("wrong").await.assert_unprocessable();
    }
    log_in("password")
        .await
        .assert_invalid_messages(&[("email", "Too many attempts. Try again in")]);
    assert_security_event::<Lockout>(&events, |event| event.login == editor.email && event.ip == "10.0.2.1");
    events.assert_dispatched_times::<LoginFailed>(5);
    Ok(())
}

#[laravel::test]
async fn a_reset_link_request_and_a_reset_are_security_events(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let events = event::fake();
    let mail = mail::fake();
    let ada = create!(User::factory().has(User::publications, &forge) { email: "ada@example.test" }).await?;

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
        event.email == "ada@example.test" && event.ip == "10.0.3.1"
    });
    assert_security_event::<PasswordResetRequested>(&events, |event| event.email == "nobody@example.test");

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
    let forge = forge().await?;
    let events = event::fake();
    let viewer = staff(Role::Viewer).await?;
    let author = staff(Role::Author).await?;
    let post = draft(&author, "The author's").await?;
    let denied = |method: &'static str, path: String| {
        let viewer = json!(viewer.id);
        move |event: &AuthorizationDenied| {
            (event.panel.as_str(), event.method.as_str(), event.path.as_str()) == ("/admin", method, path.as_str())
                && event.actor == viewer
        }
    };

    app.halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_past_challenge(&viewer)
        .await
        .assert_forbidden();
    assert_security_event::<AuthorizationDenied>(&events, denied("GET", "/admin/forge/posts/create".into()));

    // A denied save goes back to its form with the denial as a toast, and is still on the trail.
    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&viewer, "Not mine to write"))
        .acting_as_past_challenge(&viewer)
        .from("/admin/forge/posts/create")
        .await
        .assert_redirect_to("/admin/forge/posts/create");
    assert_security_event::<AuthorizationDenied>(&events, denied("POST", "/admin/forge/posts".into()));
    let edit = format!("/admin/forge/posts/{}/edit", post.id);
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Not mine to edit"))
        .acting_as_past_challenge(&viewer)
        .from(&edit)
        .await
        .assert_redirect_to(&edit);
    assert_security_event::<AuthorizationDenied>(&events, denied("PATCH", format!("/admin/forge/posts/{}", post.id)));
    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as_past_challenge(&viewer)
        .await
        .assert_forbidden();
    assert_security_event::<AuthorizationDenied>(
        &events,
        denied("POST", format!("/admin/forge/posts/{}/actions/publish", post.id)),
    );
    events.assert_dispatched_times::<AuthorizationDenied>(4);
    Ok(())
}

#[laravel::test]
async fn staff_hear_once_of_a_password_guessed_at_either_login(app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let author = staff(Role::Author).await?;
    let moderator = staff(Role::Moderator).await?;
    let guess = |path: &str, email: &str, password: &str, ip: u8| {
        app.post(path)
            .json(json!({ "email": email, "password": password }))
            .with_ip([203, 0, 113, ip])
    };

    for (path, email, ip, refusal) in [
        ("/login", author.email.as_str(), 7, "credentials"),
        ("/admin/login", moderator.email.as_str(), 8, "login details"),
        ("/login", "nobody@example.com", 9, "credentials"),
    ] {
        for _ in 0..5 {
            guess(path, email, "guess", ip)
                .await
                .assert_invalid_messages(&[("email", refusal)]);
        }
        // The right password waits too, and a second attempt sends no second warning.
        for _ in 0..2 {
            guess(path, &email.to_uppercase(), "password", ip)
                .await
                .assert_invalid_messages(&[("email", "again in")]);
        }
    }

    for (member, ip) in [(&author, "203.0.113.7"), (&moderator, "203.0.113.8")] {
        notifications.assert_database_notification_sent::<Notification>(member, |notification| {
            notification.title == "Your login was held off"
                && notification.body.as_deref().is_some_and(|body| body.contains(ip))
        });
    }
    notifications.assert_sent_times::<Notification>(2);
    Ok(())
}
