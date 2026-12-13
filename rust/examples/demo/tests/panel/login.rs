//! Logging in to the panel: the password check, the plain form that works before the bundle runs,
//! the intended page, the throttle, the timebox around the password, and the staff member that
//! `make:halogen-user` creates.

use std::time::{Duration, Instant};

use app::admin::resources::StaffResource;
use app::models::{Role, User};
use halogen::events::LoginFailed;
use halogen::testing::prelude::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::{event, task};

use crate::support::ActingAsStaff;
use crate::support::{CHALLENGE, forge, pass_challenge, staff};

#[laravel::test]
async fn staff_log_in_through_the_panel(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    app.post("/admin/login")
        .json(json!({ "email": editor.email, "password": "wrong" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    // The password leads to the second factor, which logs the editor in.
    let login = app
        .post("/admin/login")
        .json(json!({ "email": editor.email, "password": "password" }))
        .await;
    app.get("/admin/forge")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/admin/login");
    let session = pass_challenge(&app, &login, &editor).await;
    session.assert_redirect_to("/admin/forge");
    app.get("/admin/forge").with_cookies_from(&session).await.assert_ok();

    // The address is looked up as its field trims it, as a paste with a trailing space leaves it.
    app.post("/admin/login")
        .json(json!({ "email": format!("  {}  ", editor.email), "password": "password" }))
        .await
        .assert_redirect_to(CHALLENGE);
    Ok(())
}

#[laravel::test]
async fn the_login_form_shows_the_staff_notice_above_its_fields(app: Application) -> laravel::Result<()> {
    app.get("/admin/login")
        .await
        .assert_halogen()
        .component("Halogen/Auth/Login")
        .equals("url", "http://localhost/admin/login")
        .equals("requestPasswordResetUrl", "http://localhost/admin/forgot-password")
        .equals("form.components.0.component", "Text")
        .equals(
            "form.components.0.content",
            "For The Forge's staff: new colleagues set their password from the link in their invitation.",
        )
        .equals("form.components.1.name", "email")
        .equals("form.components.1.autocomplete", "username")
        .equals("form.components.2.name", "password")
        .equals("form.components.2.revealable", true)
        .equals("form.components.2.autocomplete", "current-password")
        .equals("form.components.3.name", "remember");
    Ok(())
}

#[laravel::test]
async fn the_login_page_draws_a_plain_form_before_the_bundle_runs(app: Application) -> laravel::Result<()> {
    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_see_html(
            r#"<form class="card" method="post" action="http://localhost/admin/login" data-halogen-login>"#,
        )
        .assert_see_html(r#"<input type="hidden" name="_token""#)
        .assert_see_html(r#"<label for="halogen-login-email">Email address</label>"#)
        .assert_see_html(r#"name="email" type="email" autocomplete="username" required autofocus"#)
        .assert_see_html(r#"name="password" type="password" autocomplete="current-password" required>"#)
        .assert_see_html(r#"<input name="remember" type="checkbox" value="1">"#)
        .assert_see_html(r#"<button type="submit">Log in</button>"#);
    Ok(())
}

#[laravel::test]
async fn the_plain_form_logs_in_and_leads_to_the_intended_page(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let guest = app.halogen().tenant(&forge).index::<StaffResource>().await;
    guest.assert_redirect_to("/admin/login");

    // A browser without the bundle posts the form as it is, with "Remember me" ticked.
    let login = app
        .post("/admin/login")
        .with_cookies_from(&guest)
        .from("/admin/login")
        .form([
            ("email", admin.email.as_str()),
            ("password", "password"),
            ("remember", "1"),
        ])
        .await;
    pass_challenge(&app, &login, &admin)
        .await
        .assert_redirect_to("/admin/forge/staff")
        .assert_authenticated_as(&admin);
    Ok(())
}

#[laravel::test]
async fn a_refused_plain_form_comes_back_with_its_error_and_the_login(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let refused = app
        .post("/admin/login")
        .from("/admin/login")
        .form([("email", editor.email.as_str()), ("password", "wrong")])
        .await;
    refused
        .assert_redirect_back_with_errors(&["email"])
        .assert_session_has_input("email", &editor.email)
        .assert_session_missing_input("password")
        .assert_guest();

    // The page draws the form again with the error by its field and the login as typed.
    app.get("/admin/login")
        .with_cookies_from(&refused)
        .await
        .assert_see_html(r#"aria-invalid="true" aria-describedby="halogen-login-error""#)
        .assert_see_html(r#"<p id="halogen-login-error" class="error">These credentials do not match our records.</p>"#)
        .assert_see_html(&format!(r#"value="{}""#, editor.email));
    Ok(())
}

#[laravel::test]
async fn a_plain_form_from_another_site_without_its_token_is_refused(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    app.post("/admin/login")
        .header("sec-fetch-site", "cross-site")
        .form([("email", editor.email.as_str()), ("password", "password")])
        .await
        .assert_forbidden()
        .assert_guest();
    Ok(())
}

/// How long the password step takes at least: the panel's default timebox.
const TIMEBOX: Duration = Duration::from_millis(500);

// On the real clock: tokio's paused clock jumps to the next timer whenever the runtime waits for the
// database, which is the request's own 30-second timeout, so it can't time a request that queries.
#[laravel::test]
async fn the_password_step_takes_the_timebox_whatever_it_finds(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let attempts = [
        (editor.email.as_str(), "password", 302),
        (editor.email.as_str(), "wrong", 422),
        ("nobody@theforge.example", "password", 422),
    ];
    for (ip, (email, password, status)) in (1..).zip(attempts) {
        let started = Instant::now();
        app.post("/admin/login")
            .json(json!({ "email": email, "password": password }))
            .with_ip([10, 0, 5, ip])
            .await
            .assert_status(status);
        let elapsed = started.elapsed();
        assert!(elapsed >= TIMEBOX, "{email} with {password}: {elapsed:?}");
    }
    Ok(())
}

#[laravel::test]
async fn logged_in_staff_skip_the_login_page_and_return_to_the_intended_page(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    app.get("/admin/login")
        .acting_as_staff(&admin)
        .await
        .assert_redirect_to("/admin");

    let guest = app.halogen().tenant(&forge).index::<StaffResource>().await;
    guest.assert_redirect_to("/admin/login");
    let login = app
        .post("/admin/login")
        .with_cookies_from(&guest)
        .json(json!({ "email": admin.email, "password": "password" }))
        .await;
    pass_challenge(&app, &login, &admin)
        .await
        .assert_redirect_to("/admin/forge/staff");
    Ok(())
}

/// Whether `response` refuses a login over its limit: invalid input on the login field that names the
/// seconds to wait, so that the form stays.
fn is_throttled(response: &TestResponse) -> bool {
    response.status() == 422
        && response.json()["errors"]["email"][0]
            .as_str()
            .is_some_and(|message| message.starts_with("Too many attempts. Try again in"))
}

#[laravel::test]
async fn a_sixth_failed_login_keeps_the_form_and_names_the_wait(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    for _ in 0..5 {
        app.post("/admin/login")
            .json(json!({ "email": editor.email, "password": "wrong" }))
            .await
            .assert_unprocessable()
            .assert_invalid_messages(&[("email", "These credentials do not match our records.")]);
    }
    // Even the right password waits out the minute that the first failure started.
    let response = app
        .post("/admin/login")
        .json(json!({ "email": editor.email, "password": "password" }))
        .await;
    assert!(is_throttled(&response), "{}", response.json());
    let message = response.json()["errors"]["email"][0]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    assert!(message.ends_with(" seconds."), "{message}");
    Ok(())
}

#[laravel::test]
async fn one_address_that_tries_many_accounts_is_throttled_after_the_fifth(app: Application) -> laravel::Result<()> {
    // The whole newsroom logs in from the office's one address: a password that passes doesn't count.
    for _ in 0..6 {
        let member = staff(Role::Author).await?;
        app.post("/admin/login")
            .json(json!({ "email": member.email, "password": "password" }))
            .await
            .assert_redirect_to(CHALLENGE);
    }

    // A password tried on 30 accounts, a bcrypt each, stops after the fifth, whatever the account.
    let editor = staff(Role::Editor).await?;
    for attempt in 0..30 {
        let response = app
            .post("/admin/login")
            .json(json!({ "email": format!("staff{attempt}@theforge.example"), "password": "password" }))
            .await;
        response.assert_unprocessable();
        assert_eq!(is_throttled(&response), attempt >= 5, "attempt {attempt}");
    }
    let response = app
        .post("/admin/login")
        .json(json!({ "email": editor.email, "password": "password" }))
        .await;
    assert!(is_throttled(&response));
    Ok(())
}

#[laravel::test]
async fn a_spray_sent_at_once_checks_no_password_past_the_fifth(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    // Twelve accounts tried at once from one address: each attempt passes the address's bucket only
    // once the failures before it count.
    let attempts = (0..12).map(|attempt| {
        app.post("/admin/login")
            .json(json!({ "email": format!("staff{attempt}@theforge.example"), "password": "password" }))
            .with_ip([10, 0, 4, 1])
            .into_future()
    });
    let responses = task::map(attempts, 12, async |attempt| Ok::<_, laravel::Error>(attempt.await)).await?;
    let refused = responses.iter().filter(|response| is_throttled(response)).count();
    assert_eq!(refused, 7);
    events.assert_dispatched_times::<LoginFailed>(5);
    Ok(())
}

#[laravel::test]
async fn make_halogen_user_creates_a_staff_member_who_logs_in(app: Application) -> laravel::Result<()> {
    app.command_args([
        "make:halogen-user",
        "--name=Linh Tran",
        "--email=linh@theforge.example",
        "--password=a long secret",
        "--role=editor",
        "--verified",
    ])
    .await
    .assert_successful()
    .assert_error_output_contains("Created linh@theforge.example.");
    // The new editor logs in, and sets up a second factor before anything else.
    let login = app
        .post("/admin/login")
        .json(json!({ "email": "linh@theforge.example", "password": "a long secret" }))
        .await;
    login.assert_redirect_to("/admin");
    app.get("/admin/forge")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/admin/multi-factor-authentication/set-up");

    // It asks for what it isn't given, the password without showing it, and refuses a taken address.
    app.command("make:halogen-user --verified")
        .expects_question("Name", "Minh Pham")
        .expects_question("Email address", "minh@theforge.example")
        .expects_password("Password", "another secret")
        .expects_choice("Role", Role::Moderator)
        .await
        .assert_successful();
    let minh = User::query()
        .filter(User::email.eq("minh@theforge.example"))
        .first_or_fail()
        .await?;
    assert_eq!((minh.name.as_str(), minh.role), ("Minh Pham", Role::Moderator));
    assert!(minh.email_verified_at.is_some());
    // The panel's email rule and the application's password rule, which the panel's own forms enforce.
    app.command("make:halogen-user --name=Linh --email=linh@theforge.example --password=a-long-secret --role=viewer")
        .await
        .assert_failed()
        .assert_error_output_contains("The email has already been taken.");
    app.command("make:halogen-user --name=Linh --email=linh.theforge.example --password=x --role=viewer")
        .await
        .assert_failed()
        .assert_error_output_contains("The email field must be a valid email address.")
        .assert_error_output_contains("at least 8 characters");
    Ok(())
}
