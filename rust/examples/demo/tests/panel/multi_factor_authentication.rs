//! The staff's second factor: the challenge after the password, the codes of their authenticator
//! app and its recovery codes, the codes by email, their passkeys, the session that logged in
//! elsewhere, the set-up that admins and editors can't skip, the confirmation before any change of a
//! factor, and the reset that an admin does for a colleague who lost their phone.

use app::admin::actions::ResetMultiFactorAuthentication;
use app::admin::profile::ProfilePage;
use app::admin::resources::StaffResource;
use app::models::{Role, User};
use app::policies::AdminPolicy;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use halogen::accounts::{
    AppAuthentication, HasAppAuthentication, HasEmailAuthentication, HasPasskeys, MultiFactorAuthentication,
    PasskeyAuthentication,
};
use halogen::events::{LoggedIn, LoginFailed, LoginFailure, SecondFactorChanged, SecondFactorFailed};
use halogen::mail::EmailAuthenticationCode;
use halogen::testing::prelude::*;
use halogen::testing::{FakeAuthenticator, app_authentication_code, assert_security_event};
use halogen::{Panel, PanelId, Status, ability};
use halogen_react::React;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{db, mail, task};
use serde_json::Value;

use crate::support::{forge, staff};

/// The panel's multi-factor challenge, where its password step leads staff.
const CHALLENGE: &str = "/admin/multi-factor-authentication/challenge";

const SET_UP: &str = "/admin/multi-factor-authentication/set-up";

/// The password step of `member`'s login, which leads to the challenge.
async fn log_in(app: &Application, member: &User) -> TestResponse {
    let login = app
        .post("/admin/login")
        .json(json!({ "email": member.email, "password": "password" }))
        .await;
    login.assert_redirect_to(CHALLENGE);
    login
}

/// The answer `answer` to the challenge that `login` leads to.
async fn answer(app: &Application, login: &TestResponse, answer: Value) -> TestResponse {
    app.post(CHALLENGE).with_cookies_from(login).json(answer).await
}

/// The code of `member`'s authenticator app at `offset` from now.
fn code_at(member: &User, offset: i64) -> String {
    let secret = member
        .app_authentication_secret()
        .expect("the member has an authenticator app");
    let time = (laravel::now() + offset.seconds()).timestamp();
    AppAuthentication::<User>::code_at(secret, time).expect("a base32 secret")
}

#[laravel::test]
async fn a_code_passes_once_and_an_older_one_never(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let editor = staff(Role::Editor).await?;
    let code = app_authentication_code(&editor);
    answer(
        &app,
        &log_in(&app, &editor).await,
        json!({ "provider": "app", "code": code }),
    )
    .await
    .assert_redirect_to("/admin");

    // The same code on the next login, and the one before it, are spent.
    let events = laravel::event::fake();
    let login = log_in(&app, &editor).await;
    for code in [code, code_at(&editor, -30)] {
        answer(&app, &login, json!({ "provider": "app", "code": code }))
            .await
            .assert_invalid(&["code"]);
    }
    for repeated in [false, true] {
        assert_security_event::<SecondFactorFailed>(&events, |event| {
            event.panel == "/admin"
                && event.actor == json!(editor.id)
                && event.factor == "app"
                && event.repeated == repeated
        });
    }
    // The next period's code passes, once the clock reaches it or a period before.
    answer(&app, &login, json!({ "provider": "app", "code": code_at(&editor, 30) }))
        .await
        .assert_redirect_to("/admin");
    Ok(())
}

#[laravel::test]
async fn of_two_challenges_that_send_one_code_at_once_one_passes(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let editor = staff(Role::Editor).await?;
    let first = log_in(&app, &editor).await;
    let second = log_in(&app, &editor).await;
    let code = app_authentication_code(&editor);
    let answers = [&first, &second].map(|login| {
        app.post(CHALLENGE)
            .with_cookies_from(login)
            .json(json!({ "provider": "app", "code": code }))
            .into_future()
    });
    let responses = task::map(answers, 2, async |answer| Ok::<_, laravel::Error>(answer.await)).await?;
    let statuses: Vec<u16> = responses.iter().map(|response| response.status().as_u16()).collect();
    assert_eq!(
        statuses.iter().filter(|status| **status == 302).count(),
        1,
        "{statuses:?}"
    );
    assert_eq!(
        statuses.iter().filter(|status| **status == 422).count(),
        1,
        "{statuses:?}"
    );
    Ok(())
}

/// The options of the passkey ceremony that the challenge page `response` started.
fn passkey_options(response: &TestResponse) -> Value {
    response
        .assert_halogen()
        .prop("passkeyOptions")
        .cloned()
        .expect("the passkey's ceremony")
}

/// Adds `laptop`'s passkey to `member`'s profile, as its dialog does.
async fn add_passkey(app: &Application, member: &User, laptop: &FakeAuthenticator) {
    add_passkey_with(app, member, |options| laptop.create(options)).await;
}

async fn add_passkey_with(app: &Application, member: &User, create: impl FnOnce(&Value) -> String) {
    let created = app
        .get("/admin/multi-factor-authentication/passkeys/create")
        .acting_as_past_challenge(member)
        .with_password_confirmed(member)
        .header("accept", "application/json")
        .await;
    created.assert_ok().assert_header("cache-control", "no-store");
    app.post("/admin/multi-factor-authentication/passkeys")
        .with_cookies_from(&created)
        .acting_as_past_challenge(member)
        .with_password_confirmed(member)
        .json(json!({ "name": "Work laptop", "credential": create(&created.json()) }))
        .from("/admin/forge/profile")
        .await
        .assert_redirect_to("/admin/forge/profile");
}

#[laravel::test]
async fn a_passkey_answers_the_challenge_that_asked_for_it_and_no_earlier_one(app: Application) -> laravel::Result<()> {
    let author = staff(Role::Author).await?;
    let laptop = FakeAuthenticator::with_id(b"forge-work-laptop");
    add_passkey(&app, &author, &laptop).await;
    let author = User::find_or_fail(author.id).await?;
    assert_eq!(
        author
            .passkeys()
            .iter()
            .map(|passkey| passkey.name.as_str())
            .collect::<Vec<_>>(),
        ["Work laptop"]
    );

    // Each visit of the challenge starts a ceremony of its own, which replaces the one before it.
    let login = log_in(&app, &author).await;
    let challenge = format!("{CHALLENGE}?provider=passkey");
    let earlier = passkey_options(&app.get(&challenge).with_cookies_from(&login).await);
    let later = passkey_options(&app.get(&challenge).with_cookies_from(&login).await);
    assert_ne!(earlier["publicKey"]["challenge"], later["publicKey"]["challenge"]);
    answer(
        &app,
        &login,
        json!({ "provider": "passkey", "code": laptop.get(&earlier, 1) }),
    )
    .await
    .assert_unprocessable()
    .assert_invalid(&["code"]);
    app.get("/admin/forge")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/admin/login");

    // A failed answer ends its ceremony too, so the page starts another, which the passkey answers.
    let options = passkey_options(&app.get(&challenge).with_cookies_from(&login).await);
    let session = answer(
        &app,
        &login,
        json!({ "provider": "passkey", "code": laptop.get(&options, 1) }),
    )
    .await;
    session.assert_redirect_to("/admin/forge");
    app.get("/admin/forge").with_cookies_from(&session).await.assert_ok();
    let author = User::find_or_fail(author.id).await?;
    assert!(author.passkeys()[0].last_used_at.is_some());
    Ok(())
}

#[laravel::test]
async fn a_passkey_signs_its_writer_in_from_the_login_page_until_they_remove_it(
    app: Application,
) -> laravel::Result<()> {
    let author = staff(Role::Author).await?;
    let laptop = FakeAuthenticator::with_id(b"forge-login-laptop");
    add_passkey(&app, &author, &laptop).await;
    let sign_in = async |counter| {
        let options = app.get("/admin/login/passkey").await;
        options.assert_ok();
        app.post("/admin/login/passkey")
            .with_cookies_from(&options)
            .json(json!({ "credential": laptop.get(&options.json(), counter), "remember": false }))
            .await
    };

    let events = laravel::event::fake();
    let session = sign_in(1).await;
    session.assert_redirect_to("/admin");
    assert_security_event::<LoggedIn>(&events, |event| event.actor == json!(author.id));
    app.get("/admin/forge").with_cookies_from(&session).await.assert_ok();

    let id = User::find_or_fail(author.id).await?.passkeys()[0].id();
    app.delete(format!("/admin/multi-factor-authentication/passkeys/{id}"))
        .acting_as_past_challenge(&author)
        .with_password_confirmed(&author)
        .from("/admin/forge/profile")
        .await
        .assert_redirect_to("/admin/forge/profile");
    assert_security_event::<SecondFactorChanged>(&events, |event| {
        event.actor == json!(author.id) && event.factor == "passkey" && !event.enabled
    });
    sign_in(2).await.assert_unprocessable().assert_invalid(&["credential"]);
    assert_security_event::<LoginFailed>(&events, |event| {
        event.login == "passkey" && event.reason == LoginFailure::Credentials
    });
    Ok(())
}

#[laravel::test]
async fn a_passkey_of_halogen_0_5_answers_the_challenge_and_signs_its_writer_in(
    app: Application,
) -> laravel::Result<()> {
    let author = staff(Role::Author).await?;
    let laptop = FakeAuthenticator::with_id(b"forge-former-laptop");
    // 0.5 made the handle of the ID alone.
    let former = Uuid::new_v5(
        &Uuid::from_u128(0x6a7c_1f0e_4d2b_5e83_9c41_0b6f_2d8a_73e5),
        author.id.to_string().as_bytes(),
    );
    add_passkey_with(&app, &author, |options| {
        let mut options = options.clone();
        options["publicKey"]["user"]["id"] = json!(URL_SAFE_NO_PAD.encode(former));
        laptop.create(&options)
    })
    .await;

    let login = log_in(&app, &author).await;
    let options = passkey_options(
        &app.get(format!("{CHALLENGE}?provider=passkey"))
            .with_cookies_from(&login)
            .await,
    );
    answer(
        &app,
        &login,
        json!({ "provider": "passkey", "code": laptop.get(&options, 1) }),
    )
    .await
    .assert_redirect_to("/admin");
    let options = app.get("/admin/login/passkey").await;
    app.post("/admin/login/passkey")
        .with_cookies_from(&options)
        .json(json!({ "credential": laptop.get(&options.json(), 2), "remember": false }))
        .await
        .assert_redirect_to("/admin");
    Ok(())
}

/// The newsroom's desk, a second staff panel on the Forge's host with a passkey login of its own.
struct Desk;

impl PanelId for Desk {
    const ID: &'static str = "desk";
}

fn with_a_second_passkey_login() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(ability!(AdminPolicy::view_panel))
                    .id::<Desk>()
                    .path("/desk")
                    .renderer::<React>()
                    .profile::<ProfilePage>()
                    .multi_factor_authentication(
                        MultiFactorAuthentication::new().passkeys(PasskeyAuthentication::new()),
                    )
                    .passkey_login(),
            );
        })
        .create()
}

#[laravel::test(app = with_a_second_passkey_login)]
async fn the_first_panel_with_a_passkey_login_on_the_host_answers_its_passkey_endpoints(app: Application) {
    app.get("/.well-known/passkey-endpoints")
        .await
        .assert_ok()
        .assert_exact_json(json!({ "enroll": "http://localhost/admin", "manage": "http://localhost/admin" }));
    app.get("/desk/login/passkey").await.assert_ok();
}

/// Turns `member`'s authenticator app on through their profile, as the set-up dialog does, and
/// returns the recovery codes that it flashed, with the session's last answer. The member's own
/// value is then stale: read them again.
async fn set_up_app(app: &Application, member: &User) -> (Vec<String>, TestResponse) {
    let created = app
        .get("/admin/multi-factor-authentication/app/create")
        .acting_as_past_challenge(member)
        .with_password_confirmed(member)
        .header("accept", "application/json")
        .await;
    created.assert_ok().assert_header("cache-control", "no-store");
    let secret = created.json()["secret"].as_str().unwrap_or_default().to_owned();
    assert!(
        created.json()["url"]
            .as_str()
            .is_some_and(|url| url.starts_with("otpauth://totp/The%20Forge:")),
        "{}",
        created.json()
    );
    let code = AppAuthentication::<User>::code_at(&secret, laravel::now().timestamp()).expect("a base32 secret");
    let events = laravel::event::fake();
    let stored = app
        .post("/admin/multi-factor-authentication/app")
        .with_cookies_from(&created)
        .acting_as_past_challenge(member)
        .with_password_confirmed(member)
        .json(json!({ "code": code }))
        .from("/admin/forge/profile")
        .await;
    stored.assert_redirect_to("/admin/forge/profile");
    assert_security_event::<SecondFactorChanged>(&events, |event| {
        event.actor == json!(member.id) && event.factor == "app" && event.enabled
    });
    let member = User::find_or_fail(member.id).await.expect("the member");
    let profile = app
        .get("/admin/forge/profile")
        .with_cookies_from(&stored)
        .acting_as_past_challenge(&member)
        .await;
    let page = profile.assert_halogen();
    page.assert_notified(Status::Success, "Authenticator app turned on")
        .equals("multiFactorAuthentication.app.isEnabled", true)
        .equals("multiFactorAuthentication.app.recoveryCodesRemaining", 8);
    let codes = page.page().flash["recoveryCodes"].clone();
    let codes: Vec<String> = serde_json::from_value(codes).expect("the recovery codes, flashed once");
    (codes, profile)
}

#[laravel::test]
async fn recovery_codes_show_once_and_are_stored_hashed_and_encrypted(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    app.freeze_time();
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .without_multi_factor_authentication()
        .create()
        .await?;
    let (codes, profile) = set_up_app(&app, &author).await;
    assert_eq!(codes.len(), 8);
    let author = User::find_or_fail(author.id).await?;

    // The dialog shows them once: the next visit's props hold none.
    let again = app
        .get("/admin/forge/profile")
        .with_cookies_from(&profile)
        .acting_as_past_challenge(&author)
        .await;
    again.assert_ok();
    for code in &codes {
        again.assert_dont_see(code);
    }

    // The row holds the codes' hashes, encrypted as a whole.
    let stored: Option<String> = db::table("users")
        .filter(db::col("id").eq(author.id))
        .value("app_authentication_recovery_codes")
        .await?;
    let stored = stored.unwrap_or_default();
    assert!(!stored.is_empty());
    assert!(codes.iter().all(|code| !stored.contains(code.as_str())));
    assert!(!stored.contains("$2") && !stored.contains("$argon"), "{stored}");
    let author = User::find_or_fail(author.id).await?;
    assert!(
        author
            .app_authentication_recovery_codes
            .as_deref()
            .is_some_and(|hashes| hashes.iter().all(|hash| !codes.contains(hash)))
    );
    Ok(())
}

#[laravel::test]
async fn a_recovery_code_passes_once_even_when_sent_twice_at_once(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    app.freeze_time();
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .without_multi_factor_authentication()
        .create()
        .await?;
    let (codes, _) = set_up_app(&app, &author).await;
    let author = User::find_or_fail(author.id).await?;

    let first = log_in(&app, &author).await;
    let second = log_in(&app, &author).await;
    let answers = [&first, &second].map(|login| {
        app.post(CHALLENGE)
            .with_cookies_from(login)
            .json(json!({ "recovery_code": codes[0] }))
            .into_future()
    });
    let responses = task::map(answers, 2, async |answer| Ok::<_, laravel::Error>(answer.await)).await?;
    let passed = responses.iter().filter(|response| response.status() == 302).count();
    assert_eq!(passed, 1);
    let refused = responses.iter().find(|response| response.status() == 422);
    refused.expect("one refused").assert_invalid(&["recovery_code"]);

    // The other codes still pass, each once.
    let login = log_in(&app, &author).await;
    app.get(CHALLENGE)
        .with_cookies_from(&login)
        .await
        .assert_halogen()
        .equals("hasRecovery", true);
    answer(&app, &login, json!({ "recovery_code": codes[1] }))
        .await
        .assert_redirect_to("/admin");
    let author = User::find_or_fail(author.id).await?;
    assert_eq!(
        author.app_authentication_recovery_codes.as_deref().map(Vec::len),
        Some(6)
    );
    Ok(())
}

#[laravel::test]
async fn the_sixth_answer_in_a_minute_waits(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let editor = staff(Role::Editor).await?;
    let login = log_in(&app, &editor).await;
    for _ in 0..5 {
        answer(&app, &login, json!({ "provider": "app", "code": "000000" }))
            .await
            .assert_unprocessable();
    }
    // Even the right code waits out the minute.
    answer(
        &app,
        &login,
        json!({ "provider": "app", "code": app_authentication_code(&editor) }),
    )
    .await
    .assert_too_many_requests();
    app.travel(1.minutes());
    answer(
        &app,
        &login,
        json!({ "provider": "app", "code": app_authentication_code(&editor) }),
    )
    .await
    .assert_redirect_to("/admin");
    Ok(())
}

/// An author who gets their codes by email, without an authenticator app.
async fn emailed_author() -> laravel::Result<User> {
    let forge = forge().await?;
    let mut author = User::factory()
        .has(User::publications, &forge)
        .author()
        .without_multi_factor_authentication()
        .create()
        .await?;
    author.save_email_authentication(true).await?;
    Ok(author)
}

#[laravel::test]
async fn an_emailed_code_passes_its_own_challenge_for_four_minutes(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    app.freeze_time();
    let author = emailed_author().await?;

    // The challenge mails a code as it opens, and a reload mails no other.
    let login = log_in(&app, &author).await;
    for _ in 0..2 {
        app.get(CHALLENGE)
            .with_cookies_from(&login)
            .await
            .assert_halogen()
            .equals("provider", "email");
    }
    mail.assert_queued_times::<EmailAuthenticationCode>(1);
    let code = mail.email_authentication_code(&author);

    // Another browser's challenge doesn't take it.
    let elsewhere = log_in(&app, &author).await;
    answer(&app, &elsewhere, json!({ "provider": "email", "code": code }))
        .await
        .assert_invalid(&["code"]);

    // After four minutes it no longer passes.
    app.travel(5.minutes());
    answer(&app, &login, json!({ "provider": "email", "code": code }))
        .await
        .assert_invalid(&["code"]);

    // A new code passes, once.
    let fresh = log_in(&app, &author).await;
    app.get(CHALLENGE).with_cookies_from(&fresh).await.assert_ok();
    let code = mail.email_authentication_code(&author);
    answer(&app, &fresh, json!({ "provider": "email", "code": code }))
        .await
        .assert_redirect_to("/admin");
    Ok(())
}

#[laravel::test]
async fn an_emailed_code_is_in_its_readers_language(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let mut minh = emailed_author().await?;
    minh.update().locale("vi").await?;
    let login = log_in(&app, &minh).await;
    app.get(CHALLENGE)
        .header("accept-language", "en")
        .with_cookies_from(&login)
        .await
        .assert_ok();
    mail.assert_queued_where::<EmailAuthenticationCode>(|email| {
        email.subject() == "Mã đăng nhập của bạn"
            && email.html().is_some_and(|html| {
                html.contains("Nhập mã này để đăng nhập") && html.contains("Mã hết hạn sau 4 phút.")
            })
    });
    Ok(())
}

#[laravel::test]
async fn a_third_emailed_code_in_a_minute_waits(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    app.freeze_time();
    let author = emailed_author().await?;
    let login = log_in(&app, &author).await;
    app.get(CHALLENGE).with_cookies_from(&login).await.assert_ok();
    let ask_again = async || {
        app.post(format!("{CHALLENGE}/codes"))
            .with_cookies_from(&login)
            .json(json!({ "provider": "email" }))
            .from(CHALLENGE)
            .await
    };
    ask_again().await.assert_redirect_to(CHALLENGE);
    ask_again().await.assert_status(429).assert_header("retry-after", "30");
    // The opening's code and the first new one went out, and the last still passes.
    mail.assert_queued_times::<EmailAuthenticationCode>(2);
    let code = mail.email_authentication_code(&author);
    answer(&app, &login, json!({ "provider": "email", "code": code }))
        .await
        .assert_redirect_to("/admin");
    Ok(())
}

#[laravel::test]
async fn a_new_password_or_an_expired_challenge_returns_to_the_login_page(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let mut editor = staff(Role::Editor).await?;
    let login = log_in(&app, &editor).await;
    editor.update().password("a new long password").await?;
    answer(
        &app,
        &login,
        json!({ "provider": "app", "code": app_authentication_code(&editor) }),
    )
    .await
    .assert_redirect_to("/admin/login");
    app.get("/admin/forge")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/admin/login");

    let admin = staff(Role::Admin).await?;
    let login = log_in(&app, &admin).await;
    app.travel(11.minutes());
    answer(
        &app,
        &login,
        json!({ "provider": "app", "code": app_authentication_code(&admin) }),
    )
    .await
    .assert_redirect_to("/admin/login");
    Ok(())
}

#[laravel::test]
async fn a_session_logged_in_elsewhere_meets_the_challenge_first(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let editor = staff(Role::Editor).await?;
    // The framework's own login, as a page of the host's would leave the session.
    let elsewhere = app.get("/admin/forge/posts").acting_as(&editor).await;
    elsewhere.assert_redirect_to(CHALLENGE);
    app.get("/admin/forge/posts")
        .acting_as(&editor)
        .header("accept", "application/json")
        .await
        .assert_forbidden();
    app.get(CHALLENGE)
        .with_cookies_from(&elsewhere)
        .acting_as(&editor)
        .await
        .assert_halogen()
        .equals("isLoggedIn", true);

    let passed = app
        .post(CHALLENGE)
        .with_cookies_from(&elsewhere)
        .acting_as(&editor)
        .json(json!({ "provider": "app", "code": app_authentication_code(&editor) }))
        .await;
    passed.assert_redirect_to("/admin/forge/posts");
    app.get("/admin/forge/posts")
        .with_cookies_from(&passed)
        .acting_as(&editor)
        .await
        .assert_ok();
    // The test kit's marker stands for a passed challenge.
    app.get("/admin/forge/posts")
        .acting_as_past_challenge(&editor)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn the_challenge_and_the_set_up_share_nothing_of_the_users_panel(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let without_one = User::factory()
        .has(User::publications, &forge)
        .without_multi_factor_authentication()
        .create()
        .await?;
    for (page, user) in [(CHALLENGE, &editor), (SET_UP, &without_one)] {
        let shared = app
            .get(page)
            .acting_as(user)
            .header("accept", "text/html")
            .await
            .assert_ok()
            .assert_halogen()
            .page()
            .props
            .clone();
        for prop in ["databaseNotifications", "navigationBadges", "queuedRuns", "tenants"] {
            assert!(shared.get(prop).is_none_or(Value::is_null), "{page} shares `{prop}`");
        }
        let navigation = &shared["panel"]["navigation"];
        assert!(
            navigation.is_null() || navigation.as_array().is_some_and(Vec::is_empty),
            "{page} shares {navigation}"
        );
    }
    Ok(())
}

#[laravel::test]
async fn admins_and_editors_set_a_second_factor_up_before_anything_else(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    app.freeze_time();
    let editor = User::factory()
        .has(User::publications, &forge)
        .without_multi_factor_authentication()
        .create()
        .await?;
    app.get("/admin/forge/posts")
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect_to(SET_UP);
    app.get("/admin/forge/posts")
        .acting_as_past_challenge(&editor)
        .header("accept", "application/json")
        .await
        .assert_forbidden();
    app.get(SET_UP)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .component("Halogen/Auth/SetUpRequiredMultiFactorAuthentication")
        .equals("multiFactorAuthentication.isRequired", true);

    // Writers may go without one.
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .without_multi_factor_authentication()
        .create()
        .await?;
    app.get("/admin/forge/posts")
        .acting_as_past_challenge(&author)
        .await
        .assert_ok();

    // Once the editor's app is on, the panel lets them on.
    set_up_app(&app, &editor).await;
    let editor = User::find_or_fail(editor.id).await?;
    app.get("/admin/forge/posts")
        .acting_as_past_challenge(&editor)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn a_user_confirms_twenty_times_in_ten_minutes_whatever_their_network(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let editor = staff(Role::Editor).await?;
    let confirm = async |network: u8, password: &str| {
        app.post("/admin/confirm-password")
            .acting_as_past_challenge(&editor)
            .with_ip([10, 0, network, 1])
            .header("accept", "application/json")
            .json(json!({ "password": password }))
            .await
    };
    for network in 0..20 {
        confirm(network, "wrong")
            .await
            .assert_json_missing_path("errors.password.1");
    }
    let refused = confirm(20, "password").await;
    refused.assert_status(422);
    assert!(refused.text().contains("Too many"), "{}", refused.text());
    app.travel(10.minutes());
    assert!(!confirm(21, "password").await.text().contains("Too many"));
    Ok(())
}

const FACTORS: &str = "/admin/multi-factor-authentication";

#[laravel::test]
async fn every_change_of_a_second_factor_waits_for_a_recent_confirmation(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    app.freeze_time();
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .without_multi_factor_authentication()
        .create()
        .await?;
    let (codes, _) = set_up_app(&app, &author).await;
    let author = User::find_or_fail(author.id).await?;

    let changes = [
        app.get(format!("{FACTORS}/app/create")),
        app.post(format!("{FACTORS}/app")),
        app.delete(format!("{FACTORS}/app")),
        app.post(format!("{FACTORS}/app/recovery-codes")),
        app.post(format!("{FACTORS}/email/codes")),
        app.post(format!("{FACTORS}/email")),
        app.delete(format!("{FACTORS}/email")),
        app.get(format!("{FACTORS}/passkeys/create")),
        app.post(format!("{FACTORS}/passkeys")),
        app.delete(format!("{FACTORS}/passkeys/laptop")),
    ];
    for change in changes {
        change
            .acting_as_past_challenge(&author)
            .header("accept", "application/json")
            .await
            .assert_status(423);
    }

    // Without their phone, a recovery code confirms it's them, and the app then turns off without a code.
    let refused = app
        .delete(format!("{FACTORS}/app"))
        .acting_as_past_challenge(&author)
        .from("http://localhost/admin/forge/profile")
        .await;
    refused.assert_status(303).assert_redirect_to("/admin/confirm-password");
    let confirm = |code: &str| {
        app.post("/admin/confirm-password")
            .with_cookies_from(&refused)
            .acting_as_past_challenge(&author)
            .json(json!({ "recovery_code": code }))
    };
    confirm("wrong").await.assert_invalid(&["recovery_code"]);
    let confirmed = confirm(&codes[0]).await;
    confirmed.assert_status(201);
    app.delete(format!("{FACTORS}/app"))
        .with_cookies_from(&confirmed)
        .acting_as_past_challenge(&author)
        .from("/admin/forge/profile")
        .await
        .assert_redirect_to("/admin/forge/profile");
    assert!(!User::find_or_fail(author.id).await?.has_multi_factor_authentication());
    Ok(())
}

#[laravel::test]
async fn a_login_stands_for_the_confirmation_only_where_the_panel_requires_the_factor(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory()
        .has(User::publications, &forge)
        .without_multi_factor_authentication()
        .create()
        .await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .without_multi_factor_authentication()
        .create()
        .await?;
    for (member, status) in [(&editor, 200), (&author, 423)] {
        let login = app
            .post("/admin/login")
            .json(json!({ "email": member.email, "password": "password" }))
            .await;
        login.assert_redirect_to("/admin");
        app.get(format!("{FACTORS}/app/create"))
            .with_cookies_from(&login)
            .header("accept", "application/json")
            .await
            .assert_status(status);
    }

    // A session that no login of the panel's started, such as a remember cookie's, confirms first.
    app.get(format!("{FACTORS}/app/create"))
        .acting_as(&editor)
        .header("accept", "application/json")
        .await
        .assert_status(423);
    Ok(())
}

#[laravel::test]
async fn colleagues_read_whether_a_member_has_a_second_factor(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let with = staff(Role::Author).await?;
    let without = User::factory()
        .has(User::publications, &forge)
        .author()
        .without_multi_factor_authentication()
        .create()
        .await?;
    for (member, set_up) in [(&with, true), (&without, false)] {
        app.halogen()
            .tenant(&forge)
            .edit::<StaffResource>(member.id)
            .acting_as_past_challenge(&admin)
            .await
            .assert_halogen()
            .equals("record.multi_factor_authentication", set_up);
    }
    Ok(())
}

#[laravel::test]
async fn an_admin_resets_a_colleagues_second_factors(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let editor = staff(Role::Editor).await?;
    let mut author =
        create!(User::factory().has(User::publications, &forge).author() { has_email_authentication: true }).await?;
    author.save_app_authentication_secret(None).await?;

    // Editors, and an admin on their own record, may not.
    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ResetMultiFactorAuthentication>(author.id, ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ResetMultiFactorAuthentication>(admin.id, ())
        .acting_as_past_challenge(&admin)
        .await
        .assert_forbidden();

    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ResetMultiFactorAuthentication>(author.id, ())
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ResetMultiFactorAuthentication>(editor.id, ())
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    let author = User::find_or_fail(author.id).await?;
    assert!(!author.has_multi_factor_authentication());
    let editor = User::find_or_fail(editor.id).await?;
    assert!(editor.app_authentication_secret.is_none());

    // The editor sets one up again as they next log in.
    let login = app
        .post("/admin/login")
        .json(json!({ "email": editor.email, "password": "password" }))
        .await;
    login.assert_redirect_to("/admin");
    app.get("/admin/forge")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to(SET_UP);
    // The action shows only on a record that has a factor to reset.
    app.halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<ResetMultiFactorAuthentication>(editor.id);
    Ok(())
}
