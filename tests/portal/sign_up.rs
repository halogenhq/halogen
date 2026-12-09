//! The portal's sign-up at `/write/register` (P51's `Registration`): a new freelance writer opens their account in
//! Vietnamese, joins as a contributor of no publication, verifies their address, and writes in the portal once an
//! editor adds them to a title.

use app::models::{Role, User};
use app::write::{DraftResource, Write};
use halogen::testing::prelude::*;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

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
        .equals("form.components.1.helperText", "Tên in dưới các bài viết của bạn.")
        .equals("form.components.2.name", "email")
        .equals("loginUrl", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn a_new_writer_writes_in_the_portal_once_verified_and_added_to_a_title(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let signed_up = app.post("/write/register").json(lan()).await;
    signed_up.assert_redirect_to("/write/verify-email");
    let lan = User::query()
        .filter(User::email.eq("lan@example.com"))
        .first_or_fail()
        .await?;
    assert_eq!(lan.role, Role::Contributor);
    assert_eq!(lan.locale, "vi");
    assert!(lan.email_verified_at.is_none());
    assert!(
        lan.publications().get().await?.is_empty(),
        "an editor adds them to a title"
    );

    let asked = app.get("/write").with_cookies_from(&signed_up).await;
    asked.assert_redirect_to("/write/verify-email");
    // The prompt sends the new address its link as it first shows.
    app.get("/write/verify-email")
        .with_cookies_from(&asked)
        .await
        .assert_redirect_to("/write/verify-email");
    let emails = mail.queued::<VerificationEmail>();
    assert_eq!(emails.len(), 1);
    assert!(emails[0].has_to("lan@example.com"));

    app.get(&emails[0].mailable().url)
        .with_cookies_from(&asked)
        .await
        .assert_redirect_to("/write");
    assert!(User::find_or_fail(lan.id).await?.email_verified_at.is_some());
    // No title has her yet, so the portal has nothing for her to write for.
    app.get("/write").with_cookies_from(&asked).await.assert_forbidden();

    let forge = forge().await?;
    forge.users().attach(&lan).await?;
    app.get("/write")
        .with_cookies_from(&asked)
        .await
        .assert_redirect_to("/write/forge");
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
async fn an_address_signs_up_once(app: Application) -> laravel::Result<()> {
    app.post("/write/register")
        .json(lan())
        .await
        .assert_redirect_to("/write/verify-email");
    app.post("/write/register").json(lan()).await.assert_invalid(&["email"]);
    Ok(())
}
