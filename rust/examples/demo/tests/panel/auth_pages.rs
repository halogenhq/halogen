//! The panel's auth pages (P14): the password reset, whose link requests take the timebox, the email
//! verification prompt, the profile and its password update, over laravel-rust's `Passwords`,
//! `EmailVerification` and `Auth`, and the profile's email change, which waits for its link (P51).

use std::time::{Duration, Instant};

use crate::support::{forge, staff};
use app::admin::profile::{Profile, ProfilePage};
use app::models::{Role, User};
use halogen::Status;
use halogen::events::{EmailChangeRequested, EmailChangeReverted, EmailChanged};
use halogen::mail::{EmailChangeNotice, EmailChangeVerification};
use halogen::testing::assert_security_event;
use halogen::testing::prelude::*;
use laravel::auth::events::EmailVerified;
use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::rate_limit::TooManyAttempts;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::{event, mail};
use serde_json::json;

const CHANGE_SENT: &str = "Open the link sent to new@example.test to finish the change";
const CHANGE_EXPIRED: &str = "This link has expired. Change your address again.";

/// The profile's input, in English.
fn profile() -> FormData<Profile> {
    FormData::new().set(Profile::locale, "en")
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
async fn a_link_that_fails_to_queue_gets_the_answer_of_an_unknown_login(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    // A display name with a line break is no mail header, so the mailer refuses the address.
    create!(User::factory().has(User::publications, &forge) { name: "Ada\nLovelace", email: "ada@example.test" })
        .await?;
    let version = app.halogen::<User>().asset_version().await;

    for (ip, email) in [(1, "ada@example.test"), (2, "nobody@example.test")] {
        let response = request_link(&app, &version, email, ip).await;
        response.assert_status(302).assert_redirect_to("/admin/forgot-password");
        app.get("/admin/forgot-password")
            .with_cookies_from(&response)
            .await
            .assert_halogen()
            .assert_not_notified();
    }
    mail.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn every_link_request_gets_the_same_answer_and_only_a_known_user_a_link(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    create!(User::factory().has(User::publications, &forge) { email: "ada@example.test" }).await?;
    let version = app.halogen::<User>().asset_version().await;

    // An unknown login, a staff member, and the staff member again within the minute.
    let logins = ["nobody@example.test", "ada@example.test", "ada@example.test"];
    for (ip, email) in (1..).zip(logins) {
        let response = request_link(&app, &version, email, ip).await;
        response.assert_status(302).assert_redirect_to("/admin/forgot-password");
        app.get("/admin/forgot-password")
            .with_cookies_from(&response)
            .await
            .assert_halogen()
            .assert_not_notified();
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
        .equals("email", "ada@example.test")
        .equals("isExpired", false);
    Ok(())
}

#[laravel::test]
async fn an_account_mail_is_in_its_readers_language(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    let minh = create!(User::factory().has(User::publications, &forge) { name: "Minh", email: "minh@example.test", locale: "vi" })
        .await?;
    let version = app.halogen::<User>().asset_version().await;

    // From a browser in English, whose reader isn't logged in.
    request_link(&app, &version, "minh@example.test", 1)
        .await
        .assert_redirect_to("/admin/forgot-password");
    mail.assert_queued_where::<ResetPasswordEmail>(|email| {
        email.subject() == "Đặt lại mật khẩu của bạn"
            && email.html().is_some_and(|html| html.contains("Bảo lưu mọi quyền."))
    });

    let input = profile()
        .set(Profile::name, "Minh")
        .set(Profile::email, "new@example.test")
        .set(Profile::current_password, Some("password".to_owned()));
    app.halogen()
        .tenant(&forge)
        .submit::<ProfilePage>(input)
        .acting_as_past_challenge(&minh)
        .await
        .assert_redirect_to("/admin/forge/profile");
    mail.assert_queued_where::<EmailChangeVerification>(|email| {
        email.has_to("new@example.test")
            && email.subject() == "Xác minh địa chỉ email mới của bạn"
            && email
                .html()
                .is_some_and(|html| html.contains("Mở liên kết bên dưới để dùng new@example.test"))
    });
    mail.assert_queued_where::<EmailChangeNotice>(|email| {
        email.has_to("minh@example.test")
            && email.subject() == "Địa chỉ email của bạn sắp thay đổi"
            && email
                .html()
                .is_some_and(|html| html.contains("Liên kết này hết hạn sau 24 giờ."))
    });

    let uma =
        create!(User::factory().has(User::publications, &forge).unverified() { email: "uma@example.test", locale: "vi" })
            .await?;
    visit(app.post("/admin/verify-email"), "/admin/verify-email", &version)
        .acting_as_past_challenge(&uma)
        .await
        .assert_redirect_to("/admin/verify-email");
    mail.assert_queued_where::<VerificationEmail>(|email| email.subject() == "Xác minh địa chỉ email của bạn");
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
    let version = app.halogen::<User>().asset_version().await;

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
    let version = app.halogen::<User>().asset_version().await;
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
async fn link_requests_and_resets_over_their_limits_name_the_wait(app: Application) -> laravel::Result<()> {
    let version = app.halogen::<User>().asset_version().await;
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
    let version = app.halogen::<User>().asset_version().await;

    for url in [
        "/admin",
        "/admin/forge/posts",
        "/admin/forge/posts/create",
        "/admin/forge/profile",
        "/admin/forge/meetups",
    ] {
        app.get(url)
            .acting_as_past_challenge(&uma)
            .await
            .assert_redirect_to("/admin/verify-email");
    }
    // A forced partial reload of the list, which loads the page whole, and a request that expects JSON.
    app.get("/admin/forge/posts")
        .acting_as_past_challenge(&uma)
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .header("x-inertia-partial-component", "Halogen/Resources/Index")
        .header("x-inertia-partial-data", "records")
        .await
        .assert_status(409)
        .assert_header("x-inertia-location", "http://localhost/admin/forge/posts");
    app.get("/admin/forge/posts")
        .acting_as_past_challenge(&uma)
        .header("accept", "application/json")
        .await
        .assert_forbidden();

    app.get("/admin/verify-email")
        .acting_as_past_challenge(&uma)
        .await
        .assert_halogen()
        .component("Halogen/Auth/EmailVerificationPrompt")
        .equals("email", "uma@example.test");
    app.post("/admin/logout")
        .acting_as_past_challenge(&uma)
        .await
        .assert_redirect_to("/admin/login");

    // A verified user goes on from the prompt.
    let ada = staff(Role::Editor).await?;
    app.get("/admin/verify-email")
        .acting_as_past_challenge(&ada)
        .await
        .assert_redirect_to("/admin");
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
    let version = app.halogen::<User>().asset_version().await;
    let resend =
        || visit(app.post("/admin/verify-email"), "/admin/verify-email", &version).acting_as_past_challenge(&uma);

    for _ in 0..2 {
        resend().await.assert_redirect_to("/admin/verify-email");
    }
    assert_throttled(&resend().await);
    mail.assert_queued_times::<VerificationEmail>(2);

    // A verified user goes on to the page they asked for, and gets no link.
    let ada = staff(Role::Editor).await?;
    app.post("/admin/verify-email")
        .acting_as_past_challenge(&ada)
        .await
        .assert_redirect_to("/admin");
    mail.assert_queued_times::<VerificationEmail>(2);
    Ok(())
}

#[laravel::test]
async fn a_verification_link_works_for_its_user_address_and_panel_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    let events = event::fake();
    let version = app.halogen::<User>().asset_version().await;
    let invitee = || User::factory().has(User::publications, &forge).unverified();
    let mut uma = create!(invitee() { role: Role::Author }).await?;
    let bob = create!(invitee() { role: Role::Author }).await?;
    visit(app.post("/admin/verify-email"), "/admin/verify-email", &version)
        .acting_as_past_challenge(&uma)
        .await
        .assert_redirect_to("/admin/verify-email");
    let link = mail.queued::<VerificationEmail>()[0].mailable().url.clone();
    assert!(!link.contains(&uma.email), "{link}");

    // A guest logs in first.
    app.get(&link).await.assert_redirect_to("/admin/login");
    let elsewhere = link.replace("/admin/", "/write/");
    for (user, url) in [
        (&bob, link.clone()),
        (&uma, format!("{link}0")),
        (&uma, elsewhere),
        (&uma, "/admin/verify-email/verify".to_owned()),
    ] {
        let prompt = if url.contains("/write/") {
            "/write/verify-email"
        } else {
            "/admin/verify-email"
        };
        app.get(&url)
            .acting_as_past_challenge(user)
            .await
            .assert_redirect_to(prompt);
    }
    let address = uma.email.clone();
    uma.update().email("uma@example.org".to_owned()).await?;
    app.get(&link)
        .acting_as_past_challenge(&uma)
        .await
        .assert_redirect_to("/admin/verify-email");
    uma.update().email(address).await?;
    assert!(User::find_or_fail(uma.id).await?.email_verified_at.is_none());
    assert!(User::find_or_fail(bob.id).await?.email_verified_at.is_none());

    app.travel(61.minutes());
    app.get(&link)
        .acting_as_past_challenge(&uma)
        .await
        .assert_redirect_to("/admin/verify-email");

    visit(app.post("/admin/verify-email"), "/admin/verify-email", &version)
        .acting_as_past_challenge(&uma)
        .await
        .assert_redirect_to("/admin/verify-email");
    let link = mail.queued::<VerificationEmail>()[1].mailable().url.clone();
    // Again once the address is verified, which changes nothing.
    for _ in 0..2 {
        let uma = User::find_or_fail(uma.id).await?;
        let opened = app.get(&link).acting_as_past_challenge(&uma).follow_redirects().await;
        opened.assert_ok();
    }
    assert!(User::find_or_fail(uma.id).await?.email_verified_at.is_some());
    events.assert_dispatched_times::<EmailVerified<User>>(1);
    Ok(())
}

#[laravel::test]
async fn a_seventh_opened_link_in_a_minute_is_throttled(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let uma = User::factory()
        .has(User::publications, &forge)
        .unverified()
        .create()
        .await?;
    let open = || app.get("/admin/verify-email/verify").acting_as_past_challenge(&uma);

    for _ in 0..6 {
        open().await.assert_redirect_to("/admin/verify-email");
    }
    open().await.assert_status(429);
    Ok(())
}

#[laravel::test]
async fn the_profiles_password_check_shares_the_password_updates_budget(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    let ada =
        create!(User::factory().has(User::publications, &forge) { name: "Ada", email: "ada@example.test" }).await?;
    let version = app.halogen::<User>().asset_version().await;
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
        .acting_as_past_challenge(&ada)
    };
    let update_password = |current: &str| {
        app.put("/admin/forge/password")
            .acting_as_past_challenge(&ada)
            .json(json!({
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
        .acting_as_past_challenge(&ada)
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
            .acting_as_past_challenge(&ada)
    };

    for email in ["taken@example.test", "new@example.test"] {
        submit(email, None).await.assert_invalid(&["current_password"]);
    }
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
        .acting_as_past_challenge(&ada)
        .with_cookies_from(&saved)
        .await
        .assert_halogen()
        .assert_notified(Status::Info, CHANGE_SENT);
    mail.assert_queued_times::<VerificationEmail>(0);

    // The link mailed to the new address makes it Ada's, for Ada alone, once.
    let link = mail.email_change_verification_url("new@example.test");
    let bob = staff(Role::Author).await?;
    app.get(link.as_str())
        .acting_as_past_challenge(&bob)
        .await
        .assert_forbidden();
    app.get(link.as_str())
        .acting_as_past_challenge(&ada)
        .await
        .assert_redirect_to("/admin");
    let ada = User::find_or_fail(ada.id).await?;
    assert_eq!(ada.email, "new@example.test");
    assert!(ada.email_verified_at.is_some());
    assert_security_event::<EmailChanged>(&events, |event| event.actor == json!(ada.id));
    let again = app.get(link.as_str()).acting_as_past_challenge(&ada).await;
    again.assert_redirect_to("/admin");
    app.get("/admin/forge")
        .acting_as_past_challenge(&ada)
        .with_cookies_from(&again)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, CHANGE_EXPIRED);
    Ok(())
}

#[laravel::test]
async fn both_links_of_an_email_change_opened_at_once_leave_the_old_address(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    let ada =
        create!(User::factory().has(User::publications, &forge) { name: "Ada", email: "ada@example.test" }).await?;
    let input = profile()
        .set(Profile::name, "Ada")
        .set(Profile::email, "stolen@example.test")
        .set(Profile::current_password, Some("password".to_owned()));
    app.halogen()
        .tenant(&forge)
        .submit::<ProfilePage>(input)
        .acting_as_past_challenge(&ada)
        .await
        .assert_redirect_to("/admin/forge/profile");
    let verify = mail.email_change_verification_url("stolen@example.test");
    let revert = mail.email_change_revert_url(&ada);
    let _ = tokio::join!(
        async { app.get(verify.as_str()).acting_as_past_challenge(&ada).await },
        async { app.get(revert.as_str()).await },
    );
    assert_eq!(User::find_or_fail(ada.id).await?.email, "ada@example.test");
    Ok(())
}

#[laravel::test]
async fn the_old_address_takes_an_email_change_back(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    let ada =
        create!(User::factory().has(User::publications, &forge) { name: "Ada", email: "ada@example.test" }).await?;
    let events = event::fake();
    let change = |email: &'static str| {
        let input = profile()
            .set(Profile::name, "Ada")
            .set(Profile::email, email)
            .set(Profile::current_password, Some("password".to_owned()));
        app.halogen()
            .tenant(&forge)
            .submit::<ProfilePage>(input)
            .acting_as_past_challenge(&ada)
    };

    // A change that went through goes back to the old address, which the notice's link opens without a login.
    change("stolen@example.test")
        .await
        .assert_redirect_to("/admin/forge/profile");
    let verify = mail.email_change_verification_url("stolen@example.test");
    let revert = mail.email_change_revert_url(&ada);
    app.get(verify.as_str())
        .acting_as_past_challenge(&ada)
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
        .acting_as_past_challenge(&restored)
        .await
        .assert_redirect_to("/admin");
    assert_eq!(User::find_or_fail(ada.id).await?.email, "ada@example.test");

    // A link whose signature was tampered with is refused.
    app.get(revert.replace("signature=", "signature=0").as_str())
        .await
        .assert_forbidden();
    Ok(())
}

/// The Forge with its cache in the database, whose keys hold 255 characters.
fn with_database_cache() -> Application {
    app::testing::configure().with_env("CACHE_STORE", "database").create()
}

#[laravel::test(app = with_database_cache)]
async fn a_change_to_a_long_address_is_taken_back(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    let ada =
        create!(User::factory().has(User::publications, &forge) { name: "Ada", email: "ada@example.test" }).await?;
    let label = "a".repeat(60);
    let long = format!("{label}@{label}.{label}.{label}.test");

    let input = profile()
        .set(Profile::name, "Ada")
        .set(Profile::email, long.as_str())
        .set(Profile::current_password, Some("password".to_owned()));
    app.halogen()
        .tenant(&forge)
        .submit::<ProfilePage>(input)
        .acting_as_past_challenge(&ada)
        .await
        .assert_redirect_to("/admin/forge/profile");
    let verify = mail.email_change_verification_url(&long);
    let revert = mail.email_change_revert_url(&ada);

    app.get(revert.as_str()).await.assert_redirect_to("/admin/login");
    app.get(verify.as_str())
        .acting_as_past_challenge(&ada)
        .await
        .assert_redirect_to("/admin");
    assert_eq!(User::find_or_fail(ada.id).await?.email, "ada@example.test");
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
        .acting_as_past_challenge(&ada)
        .await;
    saved.assert_redirect_to("/admin/forge/profile");
    let ada = User::find_or_fail(ada.id).await?;
    assert!(ada.email_verified_at.is_some());
    app.get("/admin/forge/profile")
        .acting_as_past_challenge(&ada)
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
        .acting_as_past_challenge(&minh)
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
        .acting_as_past_challenge(&minh)
        .await
        .assert_invalid(&["locale"]);
    app.halogen()
        .tenant(&forge)
        .submit::<ProfilePage>(submit("vi"))
        .acting_as_past_challenge(&minh)
        .await
        .assert_redirect_to("/admin/forge/profile");
    let minh = User::find_or_fail(minh.id).await?;
    assert_eq!(
        (minh.bio.as_deref(), minh.locale.as_str()),
        (Some("Covers releases."), "vi")
    );

    // The panel speaks Vietnamese to them from then on, whatever their browser says.
    app.get("/admin/forge")
        .acting_as_past_challenge(&minh)
        .header("accept-language", "en-US")
        .await
        .assert_halogen()
        .equals("panel.locale", "vi");
    Ok(())
}

/// Uploads `file` for the profile's portrait, as `user`, in a session of its own.
async fn upload_portrait(app: &Application, user: &User, file: Attachment) -> TestResponse {
    let forge = forge().await.expect("The Forge");
    app.halogen()
        .tenant(&forge)
        .page_upload::<ProfilePage>(Profile::avatar, file)
        .acting_as_past_challenge(user)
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
        .acting_as_past_challenge(&ada)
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
    let token = uploaded.assert_upload_token();
    app.halogen()
        .tenant(&forge)
        .submit::<ProfilePage>(
            profile()
                .set(Profile::name, "Ada")
                .set(Profile::email, "ada@example.test")
                .set(Profile::avatar, Some(token)),
        )
        .acting_as_past_challenge(&ada)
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
        .acting_as_past_challenge(&ada)
        .await
        .assert_halogen()
        .equals("record.avatar", &path)
        .has("fileUrls.avatar");
    Ok(())
}
