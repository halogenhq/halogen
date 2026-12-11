//! The panel's auth pages (P14): the password reset, whose link requests take the timebox, the email
//! verification prompt, the profile and its password update, over laravel-rust's `Passwords`,
//! `EmailVerification` and `Auth`, and the profile's email change, which waits for its link (P51).

use std::time::{Duration, Instant};

use crate::support::{ActingAsStaff, forge, staff};
use app::admin::profile::{Profile, ProfilePage};
use app::models::{Role, User};
use halogen::Status;
use halogen::events::{EmailChangeRequested, EmailChangeReverted, EmailChanged};
use halogen::testing::assert_security_event;
use halogen::testing::prelude::*;
use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::rate_limit::TooManyAttempts;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::{event, mail};
use serde_json::json;

const LINK_SENT: &str = "If an account matches, we've emailed it a link to reset its password.";
const RESET: &str = "Your password has been reset. You can log in with it now.";
const VERIFICATION_SENT: &str = "We've emailed you a new verification link.";
const CHANGE_SENT: &str = "We've emailed a link to new@example.test. Your address changes once you open it.";
const CHANGE_EXPIRED: &str = "This link is invalid or has expired.";

/// The profile's input, in English.
fn profile() -> FormData<Profile> {
    FormData::new().set(Profile::locale, "en")
}

/// The panel's asset version, which an Inertia visit sends.
async fn version(app: &Application) -> String {
    app.get("/admin/login").await.assert_inertia().page().version.clone()
}

/// `request` as an Inertia visit from `page`, as the panel's forms send it.
fn visit(request: TestRequest, page: &str, version: &str) -> TestRequest {
    request.submitted_from(page).header("x-inertia-version", version)
}

/// Asks for a reset link for `email` from the IP address `10.0.0.{ip}`.
async fn request_link(app: &Application, version: &str, email: &str, ip: u8) -> TestResponse {
    let request = app.post("/admin/forgot-password").json(json!({ "email": email }));
    visit(request, "/admin/forgot-password", version)
        .with_ip([10, 0, 0, ip])
        .await
}

/// Sets `password` with `token` for `email`, from the IP address `10.0.1.{ip}`.
async fn reset(app: &Application, email: &str, token: &str, ip: u8) -> TestResponse {
    app.post("/admin/reset-password")
        .json(json!({
            "email": email,
            "token": token,
            "password": "new-password",
            "password_confirmation": "new-password",
        }))
        .with_ip([10, 0, 1, ip])
        .await
}

async fn has_password(user: &User, password: &str) -> laravel::Result<bool> {
    let user = User::find_or_fail(user.id).await?;
    Ok(laravel::hash::check(password, &user.password).await)
}

/// Logs `email` in through the panel's login page, in a session of its own.
async fn log_in(app: &Application, email: &str, password: &str) -> TestResponse {
    let response = app
        .post("/admin/login")
        .json(json!({ "email": email, "password": password }))
        .await;
    response.assert_redirect();
    response
}

#[track_caller]
fn assert_throttled(response: &TestResponse) {
    response
        .assert_status(429)
        .assert_header_present("retry-after")
        .assert_error::<TooManyAttempts>();
    let page = response.assert_halogen();
    let toast = &page.page().flash["toasts"][0];
    assert_eq!(toast["status"], "danger");
    assert_eq!(toast["title"], "Too many attempts");
}

/// Asserts that `response` refuses a request over its limit as invalid input on the login field that
/// names the seconds to wait, so that the page keeps its form.
#[track_caller]
fn assert_waits(response: &TestResponse) {
    response.assert_invalid_messages(&[("email", "Too many attempts. Try again in")]);
}

#[laravel::test]
async fn the_login_page_links_to_the_password_reset(app: Application) -> laravel::Result<()> {
    app.get("/admin/login")
        .await
        .assert_halogen()
        .component("Halogen/Auth/Login")
        .equals("requestPasswordResetUrl", "http://localhost/admin/forgot-password");
    app.get("/admin/forgot-password")
        .await
        .assert_halogen()
        .component("Halogen/Auth/RequestPasswordReset")
        .equals("url", "http://localhost/admin/forgot-password")
        .equals("loginUrl", "http://localhost/admin/login")
        .equals("form.components.0.name", "email")
        .equals("form.components.0.type", "email");
    Ok(())
}

#[laravel::test]
async fn a_link_that_fails_to_queue_gets_the_answer_of_an_unknown_login(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    // A display name with a line break is no mail header, so the mailer refuses the address.
    create!(User::factory().has(User::publications, &forge) { name: "Ada\nLovelace", email: "ada@example.test" })
        .await?;
    let version = version(&app).await;

    for (ip, email) in [(1, "ada@example.test"), (2, "nobody@example.test")] {
        let response = request_link(&app, &version, email, ip).await;
        response.assert_status(302).assert_redirect_to("/admin/forgot-password");
        app.get("/admin/forgot-password")
            .with_cookies_from(&response)
            .await
            .assert_halogen()
            .assert_notified(Status::Success, LINK_SENT);
    }
    mail.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn every_link_request_gets_the_same_answer_and_only_a_known_user_a_link(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    create!(User::factory().has(User::publications, &forge) { email: "ada@example.test" }).await?;
    let version = version(&app).await;

    // An unknown login, a staff member, and the staff member again within the minute.
    let logins = ["nobody@example.test", "ada@example.test", "ada@example.test"];
    for (ip, email) in (1..).zip(logins) {
        let response = request_link(&app, &version, email, ip).await;
        response.assert_status(302).assert_redirect_to("/admin/forgot-password");
        app.get("/admin/forgot-password")
            .with_cookies_from(&response)
            .await
            .assert_halogen()
            .assert_notified(Status::Success, LINK_SENT);
    }

    let emails = mail.queued::<ResetPasswordEmail>();
    assert_eq!(emails.len(), 1);
    assert!(emails[0].has_to("ada@example.test"));
    let link = &emails[0].mailable().url;
    assert!(link.contains("/admin/reset-password/"), "{link}");
    app.get(link)
        .await
        .assert_halogen()
        .component("Halogen/Auth/ResetPassword")
        .equals("token", &emails[0].mailable().token)
        .equals("login", "ada@example.test")
        .equals("isExpired", false);
    Ok(())
}

/// How long a link request takes at least: the panel's default timebox.
const TIMEBOX: Duration = Duration::from_millis(500);

// On the real clock: tokio's paused clock jumps to the next timer whenever the runtime waits for the
// database, which is the request's own 30-second timeout, so it can't time a request that queries.
#[laravel::test]
async fn a_link_request_takes_the_timebox_whether_or_not_the_account_exists(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    create!(User::factory().has(User::publications, &forge) { email: "ada@example.test" }).await?;
    let version = version(&app).await;

    for (ip, email) in [(1, "ada@example.test"), (2, "nobody@example.test")] {
        let started = Instant::now();
        request_link(&app, &version, email, ip)
            .await
            .assert_redirect_to("/admin/forgot-password");
        let elapsed = started.elapsed();
        assert!(elapsed >= TIMEBOX, "{email}: {elapsed:?}");
    }
    assert_eq!(mail.queued::<ResetPasswordEmail>().len(), 1);
    Ok(())
}

#[laravel::test]
async fn a_token_that_doesnt_work_is_rejected_and_the_password_stays(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    let ada = create!(User::factory().has(User::publications, &forge) { email: "ada@example.test" }).await?;
    create!(User::factory().has(User::publications, &forge) { email: "bob@example.test" }).await?;
    let version = version(&app).await;
    let token = |n: usize| mail.queued::<ResetPasswordEmail>()[n].mailable().token.clone();

    request_link(&app, &version, "ada@example.test", 1)
        .await
        .assert_redirect();
    let replaced = token(0);
    app.travel(2.minutes());
    request_link(&app, &version, "ada@example.test", 2)
        .await
        .assert_redirect();
    let current = token(1);

    // Replaced by a newer link, and sent for another login.
    reset(&app, "ada@example.test", &replaced, 1)
        .await
        .assert_invalid(&["email"]);
    reset(&app, "bob@example.test", &current, 2)
        .await
        .assert_invalid(&["email"]);
    assert!(has_password(&ada, "password").await?);

    // The expired link shows as such, and resets nothing.
    let page = format!("/admin/reset-password/{current}?email=ada%40example.test");
    app.travel(61.minutes());
    app.get(&page).await.assert_halogen().equals("isExpired", true);
    reset(&app, "ada@example.test", &current, 3)
        .await
        .assert_invalid(&["email"]);
    assert!(has_password(&ada, "password").await?);

    // A new link works once.
    request_link(&app, &version, "ada@example.test", 3)
        .await
        .assert_redirect();
    let fresh = token(2);
    reset(&app, "ada@example.test", &fresh, 4)
        .await
        .assert_redirect_to("/admin/login");
    app.travel(1.minutes());
    reset(&app, "ada@example.test", &fresh, 5)
        .await
        .assert_invalid(&["email"]);
    assert!(has_password(&ada, "new-password").await?);
    Ok(())
}

#[laravel::test]
async fn a_reset_leads_to_the_login_page_and_ends_the_users_sessions(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    create!(User::factory().has(User::publications, &forge).author().without_multi_factor_authentication() { email: "ada@example.test" }).await?;
    let session = log_in(&app, "ada@example.test", "password").await;
    app.get("/admin/forge").with_cookies_from(&session).await.assert_ok();
    let version = version(&app).await;
    request_link(&app, &version, "ada@example.test", 1)
        .await
        .assert_redirect();
    let token = mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone();

    let response = reset(&app, "ada@example.test", &token, 1).await;
    response.assert_redirect_to("/admin/login");
    app.get("/admin/login")
        .with_cookies_from(&response)
        .await
        .assert_halogen()
        .assert_notified(Status::Success, RESET);

    app.get("/admin/forge")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/admin/login");
    log_in(&app, "ada@example.test", "new-password").await;
    Ok(())
}

#[laravel::test]
async fn link_requests_and_resets_over_their_limits_name_the_wait(app: Application) -> laravel::Result<()> {
    let version = version(&app).await;
    let reset_from = |email: &str, ip: u8| {
        let request = app.post("/admin/reset-password").json(json!({
            "email": email,
            "token": "wrong",
            "password": "new-password",
            "password_confirmation": "new-password",
        }));
        visit(request, "/admin/reset-password/wrong", &version).with_ip([10, 0, 1, ip])
    };

    // Two link requests a minute from one IP address.
    for _ in 0..2 {
        request_link(&app, &version, "ada@example.test", 1)
            .await
            .assert_redirect();
    }
    assert_waits(&request_link(&app, &version, "ada@example.test", 1).await);
    request_link(&app, &version, "ada@example.test", 2)
        .await
        .assert_redirect();

    // Two resets a minute for one login, from any address.
    for ip in 1..=2 {
        reset_from("ada@example.test", ip).await.assert_redirect();
    }
    assert_waits(&reset_from("ada@example.test", 3).await);

    // Two resets a minute from one IP address, for any login.
    for email in ["bob@example.test", "cy@example.test"] {
        reset_from(email, 4).await.assert_redirect();
    }
    assert_waits(&reset_from("dee@example.test", 4).await);

    app.travel(1.minutes());
    reset_from("ada@example.test", 3).await.assert_redirect();
    Ok(())
}

#[laravel::test]
async fn an_unverified_user_gets_the_prompt_from_every_panel_route(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let uma =
        create!(User::factory().has(User::publications, &forge).unverified() { email: "uma@example.test" }).await?;
    let version = version(&app).await;

    for url in [
        "/admin",
        "/admin/forge/posts",
        "/admin/forge/posts/create",
        "/admin/forge/profile",
        "/admin/forge/calendar",
    ] {
        app.get(url)
            .acting_as_staff(&uma)
            .await
            .assert_redirect_to("/admin/verify-email");
    }
    // A forced partial reload of the list, and a request that expects JSON.
    app.get("/admin/forge/posts")
        .acting_as_staff(&uma)
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .header("x-inertia-partial-component", "Halogen/Resources/Index")
        .header("x-inertia-partial-data", "records")
        .await
        .assert_redirect_to("/admin/verify-email");
    app.get("/admin/forge/posts")
        .acting_as_staff(&uma)
        .header("accept", "application/json")
        .await
        .assert_forbidden();

    app.get("/admin/verify-email")
        .acting_as_staff(&uma)
        .await
        .assert_halogen()
        .component("Halogen/Auth/EmailVerificationPrompt")
        .equals("email", "uma@example.test");
    app.post("/admin/logout")
        .acting_as_staff(&uma)
        .await
        .assert_redirect_to("/admin/login");

    // A verified user goes on from the prompt.
    let ada = User::factory().has(User::publications, &forge).create().await?;
    app.get("/admin/verify-email")
        .acting_as_staff(&ada)
        .await
        .assert_redirect_to("/admin");
    Ok(())
}

#[laravel::test]
async fn the_link_brings_the_user_back_to_the_page_they_asked_for(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    let uma = User::factory()
        .has(User::publications, &forge)
        .unverified()
        .create()
        .await?;

    let asked = app.get("/admin/forge/posts?page=2").acting_as_staff(&uma).await;
    asked.assert_redirect_to("/admin/verify-email");
    let resent = app
        .post("/admin/verify-email")
        .acting_as_staff(&uma)
        .with_cookies_from(&asked)
        .from("/admin/verify-email")
        .await;
    resent.assert_redirect_to("/admin/verify-email");
    app.get("/admin/verify-email")
        .acting_as_staff(&uma)
        .with_cookies_from(&resent)
        .await
        .assert_halogen()
        .assert_notified(Status::Success, VERIFICATION_SENT);

    let emails = mail.queued::<VerificationEmail>();
    assert_eq!(emails.len(), 1);
    assert!(emails[0].has_to(&uma.email));
    app.get(&emails[0].mailable().url)
        .acting_as_staff(&uma)
        .with_cookies_from(&resent)
        .await
        .assert_redirect_to("/admin/forge/posts?page=2");
    let uma = User::find_or_fail(uma.id).await?;
    assert!(uma.email_verified_at.is_some());
    app.get("/admin/forge/posts").acting_as_staff(&uma).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn a_third_link_in_a_minute_is_throttled(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    let uma = User::factory()
        .has(User::publications, &forge)
        .unverified()
        .create()
        .await?;
    let version = version(&app).await;
    let resend = || visit(app.post("/admin/verify-email"), "/admin/verify-email", &version).acting_as_staff(&uma);

    for _ in 0..2 {
        resend().await.assert_redirect_to("/admin/verify-email");
    }
    assert_throttled(&resend().await);
    mail.assert_queued_times::<VerificationEmail>(2);

    // A verified user goes on to the page they asked for, and gets no link.
    let ada = User::factory().has(User::publications, &forge).create().await?;
    app.post("/admin/verify-email")
        .acting_as_staff(&ada)
        .await
        .assert_redirect_to("/admin");
    mail.assert_queued_times::<VerificationEmail>(2);
    Ok(())
}

#[laravel::test]
async fn a_wrong_current_password_is_rejected_and_attempts_are_throttled(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let ada = User::factory().has(User::publications, &forge).create().await?;
    let update = |current: &str, confirmation: &str| {
        app.put("/admin/forge/password").acting_as_staff(&ada).json(json!({
            "current_password": current,
            "password": "new-password",
            "password_confirmation": confirmation,
        }))
    };

    for _ in 0..5 {
        update("wrong", "new-password")
            .await
            .assert_unprocessable()
            .assert_invalid(&["current_password"]);
    }
    update("password", "new-password").await.assert_status(429);
    assert!(has_password(&ada, "password").await?);

    app.travel(1.minutes());
    update("password", "other-password").await.assert_invalid(&["password"]);
    assert!(has_password(&ada, "password").await?);
    Ok(())
}

#[laravel::test]
async fn the_profiles_password_check_shares_the_password_updates_budget(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    let ada =
        create!(User::factory().has(User::publications, &forge) { name: "Ada", email: "ada@example.test" }).await?;
    let version = version(&app).await;
    let change_email = |current: &str| {
        let input = profile()
            .set(Profile::name, "Ada")
            .set(Profile::email, "new@example.test")
            .set(Profile::current_password, Some(current.to_owned()));
        visit(
            app.halogen().tenant(&forge).submit::<ProfilePage>(input),
            "/admin/forge/profile",
            &version,
        )
        .acting_as_staff(&ada)
    };
    let update_password = |current: &str| {
        app.put("/admin/forge/password").acting_as_staff(&ada).json(json!({
            "current_password": current,
            "password": "new-password",
            "password_confirmation": "new-password",
        }))
    };

    // Wrong guesses through either form count against one budget of 5 a minute.
    for _ in 0..3 {
        change_email("wrong").await.assert_invalid(&["current_password"]);
    }
    for _ in 0..2 {
        update_password("wrong").await.assert_invalid(&["current_password"]);
    }
    assert_throttled(&change_email("password").await);
    update_password("password").await.assert_status(429);
    app.assert_database_has("users", json!({ "id": ada.id, "email": "ada@example.test" }))
        .await;
    assert!(has_password(&ada, "password").await?);
    mail.assert_nothing_sent();

    // A save that keeps the email checks no password, and the budget comes back after a minute.
    app.halogen()
        .tenant(&forge)
        .submit::<ProfilePage>(
            profile()
                .set(Profile::name, "Ada Lovelace")
                .set(Profile::email, "ada@example.test"),
        )
        .acting_as_staff(&ada)
        .await
        .assert_redirect_to("/admin/forge/profile");
    app.travel(1.minutes());
    change_email("password")
        .await
        .assert_redirect_to("/admin/forge/profile");
    mail.email_change_verification_url("new@example.test");
    Ok(())
}

#[laravel::test]
async fn a_password_update_keeps_this_session_and_ends_the_others(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    create!(User::factory().has(User::publications, &forge).author().without_multi_factor_authentication() { email: "ada@example.test" }).await?;
    let this = log_in(&app, "ada@example.test", "password").await;
    let other = log_in(&app, "ada@example.test", "password").await;

    let updated = app
        .put("/admin/forge/password")
        .with_cookies_from(&this)
        .json(json!({
            "current_password": "password",
            "password": "new-password",
            "password_confirmation": "new-password",
        }))
        .from("/admin/forge/profile")
        .await;
    updated.assert_redirect_to("/admin/forge/profile");
    app.get("/admin/forge/profile")
        .with_cookies_from(&updated)
        .await
        .assert_halogen()
        .equals("isProfile", true)
        .assert_notified(Status::Success, "Password updated.");
    app.get("/admin/forge")
        .with_cookies_from(&other)
        .await
        .assert_redirect_to("/admin/login");
    log_in(&app, "ada@example.test", "new-password").await;
    Ok(())
}

#[laravel::test]
async fn a_new_email_needs_the_current_password_and_waits_for_its_link(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    let ada =
        create!(User::factory().has(User::publications, &forge) { name: "Ada", email: "ada@example.test" }).await?;
    create!(User::factory().has(User::publications, &forge) { email: "taken@example.test" }).await?;
    let submit = |email: &str, current: Option<&str>| {
        let input = profile()
            .set(Profile::name, "Ada")
            .set(Profile::email, email)
            .set(Profile::current_password, current.map(str::to_owned));
        app.halogen()
            .tenant(&forge)
            .submit::<ProfilePage>(input)
            .acting_as_staff(&ada)
    };

    submit("new@example.test", None)
        .await
        .assert_invalid(&["current_password"]);
    submit("new@example.test", Some("wrong"))
        .await
        .assert_invalid(&["current_password"]);
    submit("taken@example.test", Some("password"))
        .await
        .assert_invalid(&["email"]);
    app.assert_database_has("users", json!({ "id": ada.id, "email": "ada@example.test" }))
        .await;
    mail.assert_nothing_sent();

    // The new address waits aside: the profile keeps the old one, verified, until the link is opened.
    let events = event::fake();
    let saved = submit("new@example.test", Some("password")).await;
    saved.assert_redirect_to("/admin/forge/profile");
    let ada = User::find_or_fail(ada.id).await?;
    assert_eq!(ada.email, "ada@example.test");
    assert!(ada.email_verified_at.is_some());
    assert_security_event::<EmailChangeRequested>(&events, |event| event.actor == json!(ada.id));
    app.get("/admin/forge/profile")
        .acting_as_staff(&ada)
        .with_cookies_from(&saved)
        .await
        .assert_halogen()
        .assert_notified(Status::Info, CHANGE_SENT);
    mail.assert_queued_times::<VerificationEmail>(0);

    // The link mailed to the new address makes it Ada's, for Ada alone, once.
    let link = mail.email_change_verification_url("new@example.test");
    let bob = staff(Role::Author).await?;
    app.get(link.as_str()).acting_as_staff(&bob).await.assert_forbidden();
    app.get(link.as_str())
        .acting_as_staff(&ada)
        .await
        .assert_redirect_to("/admin");
    let ada = User::find_or_fail(ada.id).await?;
    assert_eq!(ada.email, "new@example.test");
    assert!(ada.email_verified_at.is_some());
    assert_security_event::<EmailChanged>(&events, |event| event.actor == json!(ada.id));
    let again = app.get(link.as_str()).acting_as_staff(&ada).await;
    again.assert_redirect_to("/admin");
    app.get("/admin/forge")
        .acting_as_staff(&ada)
        .with_cookies_from(&again)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, CHANGE_EXPIRED);
    Ok(())
}

#[laravel::test]
async fn the_old_address_takes_an_email_change_back(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    let events = event::fake();
    let ada =
        create!(User::factory().has(User::publications, &forge) { name: "Ada", email: "ada@example.test" }).await?;
    let change = |email: &'static str| {
        let input = profile()
            .set(Profile::name, "Ada")
            .set(Profile::email, email)
            .set(Profile::current_password, Some("password".to_owned()));
        app.halogen()
            .tenant(&forge)
            .submit::<ProfilePage>(input)
            .acting_as_staff(&ada)
    };

    // A change that went through goes back to the old address, which the notice's link opens without a login.
    change("stolen@example.test")
        .await
        .assert_redirect_to("/admin/forge/profile");
    let verify = mail.email_change_verification_url("stolen@example.test");
    let revert = mail.email_change_revert_url(&ada);
    app.get(verify.as_str())
        .acting_as_staff(&ada)
        .await
        .assert_redirect_to("/admin");
    assert_eq!(User::find_or_fail(ada.id).await?.email, "stolen@example.test");
    app.get(revert.as_str()).await.assert_redirect_to("/admin/login");
    let restored = User::find_or_fail(ada.id).await?;
    assert_eq!(restored.email, "ada@example.test");
    assert!(restored.email_verified_at.is_some());
    assert_security_event::<EmailChangeReverted>(&events, |event| event.actor == json!(ada.id));

    // A change that waits is called off: its link no longer works.
    change("other@example.test")
        .await
        .assert_redirect_to("/admin/forge/profile");
    let verify = mail.email_change_verification_url("other@example.test");
    let revert = mail.email_change_revert_url(&restored);
    app.get(revert.as_str()).await.assert_redirect_to("/admin/login");
    app.get(verify.as_str())
        .acting_as_staff(&restored)
        .await
        .assert_redirect_to("/admin");
    assert_eq!(User::find_or_fail(ada.id).await?.email, "ada@example.test");

    // A link whose signature was tampered with is refused.
    app.get(revert.replace("signature=", "signature=0").as_str())
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn a_save_that_keeps_the_email_sends_no_link(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    let ada =
        create!(User::factory().has(User::publications, &forge) { name: "Ada", email: "ada@example.test" }).await?;

    let saved = app
        .halogen()
        .tenant(&forge)
        .submit::<ProfilePage>(
            profile()
                .set(Profile::name, "Ada Lovelace")
                .set(Profile::email, "ada@example.test"),
        )
        .acting_as_staff(&ada)
        .await;
    saved.assert_redirect_to("/admin/forge/profile");
    let ada = User::find_or_fail(ada.id).await?;
    assert!(ada.email_verified_at.is_some());
    app.get("/admin/forge/profile")
        .acting_as_staff(&ada)
        .with_cookies_from(&saved)
        .await
        .assert_ok();
    mail.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn the_profile_sets_the_bio_and_the_panels_language(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let minh =
        create!(User::factory().has(User::publications, &forge) { name: "Minh", email: "minh@example.test" }).await?;

    let page = app
        .get("/admin/forge/profile")
        .acting_as_staff(&minh)
        .await
        .assert_halogen();
    page.equals("isProfile", true)
        .equals("record.locale", "en")
        .equals("record.bio", serde_json::Value::Null);
    page.equals("page.form.components.1.heading", "About you")
        .equals("page.form.components.1.children.0.name", "avatar")
        .equals("page.form.components.1.children.1.name", "bio")
        .equals("page.form.components.1.children.2.component", "Radio")
        .equals(
            "page.form.components.1.children.2.options",
            json!([{ "value": "en", "label": "English" }, { "value": "vi", "label": "Tiếng Việt" }]),
        );

    let submit = |locale: &str| {
        FormData::new()
            .set(Profile::name, "Minh")
            .set(Profile::email, "minh@example.test")
            .set(Profile::bio, Some("Covers releases.".to_owned()))
            .set(Profile::locale, locale)
    };
    app.halogen()
        .tenant(&forge)
        .submit::<ProfilePage>(submit("fr"))
        .acting_as_staff(&minh)
        .await
        .assert_invalid(&["locale"]);
    app.halogen()
        .tenant(&forge)
        .submit::<ProfilePage>(submit("vi"))
        .acting_as_staff(&minh)
        .await
        .assert_redirect_to("/admin/forge/profile");
    let minh = User::find_or_fail(minh.id).await?;
    assert_eq!(
        (minh.bio.as_deref(), minh.locale.as_str()),
        (Some("Covers releases."), "vi")
    );

    // The panel speaks Vietnamese to them from then on, whatever their browser says.
    app.get("/admin/forge")
        .acting_as_staff(&minh)
        .header("accept-language", "en-US")
        .await
        .assert_halogen()
        .equals("panel.locale", "vi");
    Ok(())
}

/// Uploads `file` for the profile's portrait, as `user`, in a session of its own.
async fn upload_portrait(app: &Application, user: &User, file: Attachment) -> TestResponse {
    app.post("/admin/forge/uploads")
        .acting_as_staff(user)
        .header("accept", "application/json")
        .form([("page", "profile"), ("field", "avatar")])
        .attach("file", file)
        .await
}

#[laravel::test]
async fn the_profile_takes_a_square_portrait(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let public = storage::fake("public")?;
    let ada = create!(User::factory().has(User::publications, &forge) { email: "ada@example.test" }).await?;
    app.halogen()
        .tenant(&forge)
        .page::<ProfilePage>()
        .acting_as_staff(&ada)
        .await
        .assert_halogen()
        .equals("page.form.components.1.children.0.avatar", true)
        .equals("page.form.components.1.children.0.circleCropper", true)
        .equals(
            "page.form.components.1.children.0.imageAspectRatio",
            json!({ "width": 1, "height": 1 }),
        );

    upload_portrait(&app, &ada, Attachment::fake_image("wide.png", 800, 400))
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("file", "The portrait field must have an aspect ratio of 1:1.")]);
    let uploaded = upload_portrait(&app, &ada, Attachment::fake_image("me.png", 500, 500)).await;
    uploaded.assert_ok();
    let token = uploaded.json()["token"]
        .as_str()
        .expect("the upload's token")
        .to_owned();
    app.halogen()
        .tenant(&forge)
        .submit::<ProfilePage>(
            profile()
                .set(Profile::name, "Ada")
                .set(Profile::email, "ada@example.test")
                .set(Profile::avatar, Some(token)),
        )
        .acting_as_staff(&ada)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect_to("/admin/forge/profile");

    let ada = User::find_or_fail(ada.id).await?;
    let path = ada.avatar.clone().expect("a portrait");
    assert!(path.starts_with("avatars/") && path.ends_with(".png"), "{path}");
    public.assert_exists(&path).await;
    app.halogen()
        .tenant(&forge)
        .page::<ProfilePage>()
        .acting_as_staff(&ada)
        .await
        .assert_halogen()
        .equals("record.avatar", &path)
        .has("fileUrls.avatar");
    Ok(())
}
