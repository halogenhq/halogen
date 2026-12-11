//! The staff's second factor: the challenge after the password, the codes of their authenticator
//! app and its recovery codes, the codes by email, their passkeys, the session that logged in
//! elsewhere, the set-up that admins and editors can't skip, and the reset that an admin does for a
//! colleague who lost their phone.

use std::collections::BTreeMap;

use app::admin::actions::ResetMultiFactorAuthentication;
use app::admin::resources::StaffResource;
use app::models::{Role, User};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use halogen::Status;
use halogen::auth::{AppAuthentication, HasAppAuthentication, HasEmailAuthentication, HasPasskeys};
use halogen::mail::EmailAuthenticationCode;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{db, mail, task};
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use serde_cbor_2::Value as Cbor;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::support::{ActingAsStaff, CHALLENGE, forge, staff};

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
async fn the_password_alone_logs_nobody_in_until_the_challenge_passes(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let editor = staff(Role::Editor).await?;
    let login = log_in(&app, &editor).await;
    app.get("/admin/forge")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/admin/login");
    app.get(CHALLENGE)
        .with_cookies_from(&login)
        .await
        .assert_halogen()
        .component("Halogen/Auth/MultiFactorChallenge")
        .equals("provider", "app")
        .equals("isLoggedIn", false)
        // The seeded editor's app has no recovery codes to offer.
        .equals("hasRecovery", false);

    answer(&app, &login, json!({ "provider": "app", "code": "000000" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["code"]);
    let session = answer(
        &app,
        &login,
        json!({ "provider": "app", "code": app_authentication_code(&editor) }),
    )
    .await;
    session.assert_redirect_to("/admin/forge");
    app.get("/admin/forge").with_cookies_from(&session).await.assert_ok();
    Ok(())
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
    let login = log_in(&app, &editor).await;
    for code in [code, code_at(&editor, -30)] {
        answer(&app, &login, json!({ "provider": "app", "code": code }))
            .await
            .assert_invalid(&["code"]);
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

/// A platform authenticator of the tests, such as a laptop's, with one passkey: a P-256 key whose
/// credential it makes with WebAuthn's `none` attestation and whose assertions it signs once the user
/// verified themselves, for the relying party `http://localhost`, the tests' `APP_URL`.
struct Authenticator {
    key: SigningKey,
    id: Vec<u8>,
}

impl Authenticator {
    fn new() -> Self {
        Self {
            key: SigningKey::from_slice(&[7; 32]).expect("a P-256 scalar"),
            id: b"forge-work-laptop".to_vec(),
        }
    }

    /// The JSON of the credential that `navigator.credentials.create` returns for `options`, the
    /// ceremony's options that the panel answered.
    fn create(&self, options: &Value) -> String {
        let point = self.key.verifying_key().to_sec1_point(false);
        let coordinate = |value: Option<&[u8]>| Cbor::Bytes(value.expect("an uncompressed point").to_vec());
        // The credential's public key as COSE writes it: EC2, ES256, P-256, x and y.
        let public_key = Cbor::Map(BTreeMap::from([
            (Cbor::Integer(1), Cbor::Integer(2)),
            (Cbor::Integer(3), Cbor::Integer(-7)),
            (Cbor::Integer(-1), Cbor::Integer(1)),
            (Cbor::Integer(-2), coordinate(point.x().map(|x| x.as_slice()))),
            (Cbor::Integer(-3), coordinate(point.y().map(|y| y.as_slice()))),
        ]));
        let id_length = u16::try_from(self.id.len()).expect("a short credential ID");
        // The user was present and verified, and the credential's data follows, with a zero AAGUID.
        let authenticator_data = [
            authenticator_data(0x45, 0),
            [0; 16].to_vec(),
            id_length.to_be_bytes().to_vec(),
            self.id.clone(),
            serde_cbor_2::to_vec(&public_key).expect("the key's CBOR"),
        ]
        .concat();
        let attestation = Cbor::Map(BTreeMap::from([
            (Cbor::Text("fmt".into()), Cbor::Text("none".into())),
            (Cbor::Text("attStmt".into()), Cbor::Map(BTreeMap::new())),
            (Cbor::Text("authData".into()), Cbor::Bytes(authenticator_data)),
        ]));
        json!({
            "id": URL_SAFE_NO_PAD.encode(&self.id),
            "rawId": URL_SAFE_NO_PAD.encode(&self.id),
            "type": "public-key",
            "response": {
                "attestationObject": URL_SAFE_NO_PAD.encode(serde_cbor_2::to_vec(&attestation).expect("the CBOR")),
                "clientDataJSON": URL_SAFE_NO_PAD.encode(client_data("webauthn.create", options)),
            },
        })
        .to_string()
    }

    /// The JSON of the assertion that `navigator.credentials.get` returns for `options`, with the
    /// signature counter at `counter`.
    fn get(&self, options: &Value, counter: u32) -> String {
        // The user was present and verified.
        let authenticator_data = authenticator_data(0x05, counter);
        let client_data = client_data("webauthn.get", options);
        let signed = [authenticator_data.as_slice(), Sha256::digest(&client_data).as_slice()].concat();
        let signature: Signature = self.key.sign(&signed);
        json!({
            "id": URL_SAFE_NO_PAD.encode(&self.id),
            "rawId": URL_SAFE_NO_PAD.encode(&self.id),
            "type": "public-key",
            "response": {
                "authenticatorData": URL_SAFE_NO_PAD.encode(&authenticator_data),
                "clientDataJSON": URL_SAFE_NO_PAD.encode(&client_data),
                "signature": URL_SAFE_NO_PAD.encode(signature.to_der().as_bytes()),
                "userHandle": null,
            },
        })
        .to_string()
    }
}

/// The authenticator data's head: the relying party's ID hashed, the flags and the counter.
fn authenticator_data(flags: u8, counter: u32) -> Vec<u8> {
    [
        Sha256::digest(b"localhost").as_slice(),
        &[flags],
        &counter.to_be_bytes(),
    ]
    .concat()
}

/// The client data that the browser writes for a ceremony of `kind` over `options`' challenge.
fn client_data(kind: &str, options: &Value) -> Vec<u8> {
    let challenge = &options["publicKey"]["challenge"];
    assert!(challenge.is_string(), "the ceremony's options: {options}");
    json!({ "type": kind, "challenge": challenge, "origin": "http://localhost", "crossOrigin": false })
        .to_string()
        .into_bytes()
}

/// The options of the passkey ceremony that the challenge page `response` started.
fn passkey_options(response: &TestResponse) -> Value {
    response
        .assert_halogen()
        .prop("passkeyOptions")
        .cloned()
        .expect("the passkey's ceremony")
}

#[laravel::test]
async fn a_passkey_answers_the_challenge_that_asked_for_it_and_no_earlier_one(app: Application) -> laravel::Result<()> {
    let author = staff(Role::Author).await?;
    let laptop = Authenticator::new();
    let created = app
        .get("/admin/multi-factor-authentication/passkeys/create")
        .acting_as_staff(&author)
        .header("accept", "application/json")
        .await;
    created.assert_ok().assert_header("cache-control", "no-store");
    app.post("/admin/multi-factor-authentication/passkeys")
        .with_cookies_from(&created)
        .acting_as_staff(&author)
        .json(json!({ "name": "Work laptop", "credential": laptop.create(&created.json()) }))
        .from("/admin/forge/profile")
        .await
        .assert_redirect_to("/admin/forge/profile");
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

/// Turns `member`'s authenticator app on through their profile, as the set-up dialog does, and
/// returns the recovery codes that it flashed, with the session's last answer. The member's own
/// value is then stale: read them again.
async fn set_up_app(app: &Application, member: &User) -> (Vec<String>, TestResponse) {
    let created = app
        .get("/admin/multi-factor-authentication/app/create")
        .acting_as_staff(member)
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
    let stored = app
        .post("/admin/multi-factor-authentication/app")
        .with_cookies_from(&created)
        .acting_as_staff(member)
        .json(json!({ "code": code }))
        .from("/admin/forge/profile")
        .await;
    stored.assert_redirect_to("/admin/forge/profile");
    let member = User::find_or_fail(member.id).await.expect("the member");
    let profile = app
        .get("/admin/forge/profile")
        .with_cookies_from(&stored)
        .acting_as_staff(&member)
        .await;
    let page = profile.assert_halogen();
    page.assert_notified(Status::Success, "Authenticator app turned on.")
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
        .acting_as_staff(&author)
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
async fn a_third_emailed_code_in_a_minute_waits(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    app.freeze_time();
    let author = emailed_author().await?;
    let login = log_in(&app, &author).await;
    app.get(CHALLENGE).with_cookies_from(&login).await.assert_ok();
    for _ in 0..2 {
        app.post(format!("{CHALLENGE}/codes"))
            .with_cookies_from(&login)
            .json(json!({ "provider": "email" }))
            .from(CHALLENGE)
            .await
            .assert_redirect_to(CHALLENGE);
    }
    // The opening's code and the first new one; the third waits, and the last code still passes.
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
    app.get("/admin/forge/posts").acting_as_staff(&editor).await.assert_ok();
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
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(SET_UP);
    app.get("/admin/forge/posts")
        .acting_as_staff(&editor)
        .header("accept", "application/json")
        .await
        .assert_forbidden();
    app.get(SET_UP)
        .acting_as_staff(&editor)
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
    app.get("/admin/forge/posts").acting_as_staff(&author).await.assert_ok();

    // Once the editor's app is on, the panel lets them on.
    set_up_app(&app, &editor).await;
    let editor = User::find_or_fail(editor.id).await?;
    app.get("/admin/forge/posts").acting_as_staff(&editor).await.assert_ok();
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
            .acting_as_staff(&admin)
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
        .acting_as_staff(&editor)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ResetMultiFactorAuthentication>(admin.id, ())
        .acting_as_staff(&admin)
        .await
        .assert_forbidden();

    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ResetMultiFactorAuthentication>(author.id, ())
        .acting_as_staff(&admin)
        .await
        .assert_redirect();
    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, ResetMultiFactorAuthentication>(editor.id, ())
        .acting_as_staff(&admin)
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
        .acting_as_staff(&admin)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<ResetMultiFactorAuthentication>(editor.id);
    Ok(())
}
