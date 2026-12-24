//! Staff sign in with GitHub, through laravel-rust's social fake: the staff member whose address
//! GitHub verified logs in, through their second factor, and nobody else gets an account.

use app::models::Role;
use halogen::Status;
use halogen::events::LoginFailed;
use halogen::testing::prelude::*;
use halogen::testing::{app_authentication_code, assert_security_event};
use laravel::auth::social::{self, Provider, User as Profile};
use laravel::event;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::staff;

const CALLBACK: &str = "/admin/auth/github/callback";

#[laravel::test]
async fn a_staff_member_signs_in_with_the_github_account_of_their_address(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let social = social::fake().with(
        Provider::GITHUB,
        Profile::fake("1234").name("Editor").verified_email(&editor.email),
    );

    app.get("/admin/auth/github/redirect")
        .await
        .assert_redirect_to("https://social.fake/github/authorize");
    social.assert_redirected(Provider::GITHUB);

    // GitHub vouches for the address, and the editor's second factor still follows.
    let callback = app.get(CALLBACK).await;
    callback.assert_redirect_to("/admin/multi-factor-authentication/challenge");
    let session = app
        .post("/admin/multi-factor-authentication/challenge")
        .with_cookies_from(&callback)
        .json(json!({ "provider": "app", "code": app_authentication_code(&editor) }))
        .await;
    session.assert_redirect_to("/admin");
    app.get("/admin/forge")
        .with_cookies_from(&session)
        .await
        .assert_halogen()
        .equals("auth.user.id", editor.id);
    Ok(())
}

#[laravel::test]
async fn github_finds_no_staff_member_for_a_stranger(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let editor = staff(Role::Editor).await?;
    let _social = social::fake().with(
        Provider::GITHUB,
        Profile::fake("99").verified_email("stranger@example.test"),
    );

    let refused = app.get(CALLBACK).await;
    refused.assert_redirect_to("/admin/login");
    app.get("/admin/login")
        .with_cookies_from(&refused)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "No account uses this login. Try another way to log in.");
    app.get("/admin/forge")
        .with_cookies_from(&refused)
        .await
        .assert_redirect_to("/admin/login");
    assert_security_event::<LoginFailed>(&events, |event| event.login == "github:99");

    // An address that GitHub doesn't vouch for links to nobody, even a staff member's.
    let _social = social::fake().with(Provider::GITHUB, Profile::fake("7").unverified_email(&editor.email));
    app.get(CALLBACK).await.assert_redirect_to("/admin/login");
    app.get("/admin/auth/gitlab/redirect").await.assert_not_found();

    // A staff member who cancels on GitHub's page is back on the login page.
    let _social = social::fake().denied(Provider::GITHUB);
    let cancelled = app.get(CALLBACK).await;
    cancelled.assert_redirect_to("/admin/login");
    app.get("/admin/login")
        .with_cookies_from(&cancelled)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Login cancelled");
    Ok(())
}

#[laravel::test]
async fn the_login_page_shows_no_social_button_without_an_oauth_app(app: Application) -> laravel::Result<()> {
    // The tests' environment, as the public deployment, has no GitHub OAuth app.
    app.get("/admin/login")
        .await
        .assert_halogen()
        .component("Halogen/Auth/Login")
        .equals("socialProviders", json!([]))
        .equals("registrationUrl", json!(null));
    Ok(())
}
