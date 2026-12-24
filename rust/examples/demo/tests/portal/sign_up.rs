//! The portal's sign-up at `/write/register` (P51's `Registration`): a new freelance writer opens their account in
//! Vietnamese, joins as a contributor of no publication, verifies their address, reads that they wait for an editor,
//! and starts on their drafts once an editor adds them to a title. A returning writer follows its link to the
//! magazine's login.

use app::models::{Role, User};
use app::write::{DraftResource, Write};
use halogen::events::Registered;
use halogen::testing::assert_security_event;
use halogen::testing::prelude::*;
use laravel::auth::{MustVerifyEmail, VerificationEmail};
use laravel::testing::prelude::*;
use laravel::{event, mail};

use crate::support::forge;

fn lan() -> serde_json::Value {
    json!({
        "name": "Lan Ngo",
        "email": "Lan@example.com",
        "password": "a long passphrase",
        "password_confirmation": "a long passphrase",
    })
}

#[laravel::test]
async fn the_sign_up_speaks_the_portals_words(app: Application) -> laravel::Result<()> {
    app.get("/write/register")
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Auth/Register")
        .equals("url", "http://localhost/write/register")
        .equals("form.components.0.component", "Callout")
        .equals("form.components.0.heading", "Cộng tác viết bài")
        .equals("form.components.1.name", "name")
        .equals("form.components.1.label", "Họ và tên")
        .equals("form.components.1.helperText", "Hiện dưới bài viết của bạn")
        .equals("form.components.2.name", "email")
        .equals("loginUrl", "http://localhost/write");
    Ok(())
}

#[laravel::test]
async fn the_sign_ups_login_link_leads_a_returning_writer_to_the_magazines_login(
    app: Application,
) -> laravel::Result<()> {
    let sign_up = app.get("/write/register").await.assert_halogen();
    let version = sign_up.page().version.clone();

    // The link is a visit of the portal's own page, which the browser loads in full, since the magazine's login page
    // is no page of the panel's, and which sends a guest there.
    app.get("/write")
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .await
        .assert_status(409)
        .assert_header("x-inertia-location", "http://localhost/write");
    app.get("/write").await.assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn a_new_writer_writes_in_the_portal_once_verified_and_added_to_a_title(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let mail = mail::fake();

    let signed_up = app.post("/write/register").json(lan()).await;
    signed_up.assert_redirect_to("/write/verify-email");
    let lan = User::query()
        .filter(User::email.eq("lan@example.com"))
        .first_or_fail()
        .await?;
    assert_security_event::<Registered>(&events, |event| event.actor == json!(lan.id));
    app.get("/write")
        .with_cookies_from(&signed_up)
        .await
        .assert_redirect_to("/write/verify-email");
    assert_eq!(lan.role, Role::Contributor);
    assert_eq!(lan.locale, "vi");
    assert!(lan.email_verified_at.is_none());
    assert!(!lan.has_verified_email());
    assert!(
        lan.publications().get().await?.is_empty(),
        "an editor adds them to a title"
    );

    // The prompt sends the new address its link as it first shows.
    let asked = app.get("/write/verify-email").with_cookies_from(&signed_up).await;
    asked.assert_redirect_to("/write/verify-email");
    let emails = mail.queued::<VerificationEmail>();
    assert_eq!(emails.len(), 1);
    assert!(emails[0].has_to("lan@example.com"));

    // The link leads back to the portal, which she never asked for on her way from the sign-up to the prompt.
    let opened = app.get(&emails[0].mailable().url).with_cookies_from(&asked).await;
    opened.assert_redirect();
    let page = opened.header("location").unwrap_or_default().to_owned();
    app.get(&page)
        .with_cookies_from(&opened)
        .await
        .assert_redirect_to("/write");
    assert!(User::find_or_fail(lan.id).await?.email_verified_at.is_some());
    // No title has her yet, so the portal tells her that she waits for an editor.
    let waiting = app.get("/write").with_cookies_from(&asked).await;
    waiting.assert_forbidden();
    waiting.assert_halogen().component("Halogen/Error").equals(
        "error.message",
        "Bạn chưa thuộc ấn phẩm nào. Nhờ biên tập viên thêm bạn.",
    );

    let forge = forge().await?;
    forge.users().attach(&lan).await?;
    app.get("/write")
        .with_cookies_from(&asked)
        .await
        .assert_redirect_to("/write/forge");
    // The portal has no dashboard: she starts on her drafts.
    app.get("/write/forge")
        .with_cookies_from(&asked)
        .await
        .assert_redirect_to("/write/forge/drafts");
    app.halogen()
        .panel::<Write>()
        .tenant(&forge)
        .index::<DraftResource>()
        .with_cookies_from(&asked)
        .await
        .assert_halogen()
        .assert_count_table_records(0);
    Ok(())
}

#[laravel::test]
async fn a_mismatched_password_creates_no_account(app: Application) -> laravel::Result<()> {
    let mut input = lan();
    input["email"] = json!("lan@example.com");
    input["password_confirmation"] = json!("another passphrase");
    app.post("/write/register")
        .json(input)
        .await
        .assert_invalid(&["password"]);
    assert!(User::first_where(User::email.eq("lan@example.com")).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn an_address_signs_up_once(app: Application) -> laravel::Result<()> {
    app.post("/write/register")
        .json(lan())
        .await
        .assert_redirect_to("/write/verify-email");
    // The address in another case is the same address. A third try would meet the sign-up's limit.
    let mut shouted = lan();
    shouted["email"] = json!("LAN@EXAMPLE.COM");
    app.post("/write/register")
        .json(shouted)
        .await
        .assert_invalid(&["email"]);
    Ok(())
}

#[laravel::test]
async fn an_empty_sign_up_names_every_field_to_fill_at_once(app: Application) -> laravel::Result<()> {
    app.post("/write/register")
        .json(json!({}))
        .await
        .assert_invalid(&["name", "email", "password"]);
    Ok(())
}
