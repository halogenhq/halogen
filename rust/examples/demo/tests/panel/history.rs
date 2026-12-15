//! What a page shares of the staff member, and the history that the browser encrypts and a logout
//! clears.

use app::admin::resources::StaffResource;
use app::models::{Role, User};
use halogen::testing::app_authentication_code;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{forge, staff};

#[laravel::test]
async fn pages_share_only_the_panel_user(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let tess =
        create!(User::factory().has(User::publications, &forge).author() { name: "Tess", email: "tess@example.com", api_token: "tok_secret" }).await?;

    app.halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_past_challenge(&tess)
        .await
        .assert_halogen()
        .equals(
            "auth.user",
            json!({ "id": tess.id, "name": "Tess (Author)", "email": "tess@example.com", "avatarUrl": null }),
        );
    app.get("/admin/login")
        .await
        .assert_halogen()
        .equals("auth.user", Value::Null);
    Ok(())
}

#[laravel::test]
async fn panel_pages_are_encrypted_in_the_history(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let colleague = staff(Role::Editor).await?;

    let index = app
        .halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_past_challenge(&admin)
        .await;
    assert!(index.assert_inertia().page().encrypt_history);
    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<StaffResource>(colleague.id)
        .acting_as_past_challenge(&admin)
        .await;
    assert!(edit.assert_inertia().page().encrypt_history);
    assert!(app.get("/admin/login").await.assert_inertia().page().encrypt_history);
    Ok(())
}

#[laravel::test]
async fn logging_out_clears_the_history(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let login = app
        .post("/admin/login")
        .json(json!({ "email": editor.email, "password": "password" }))
        .await;
    login.assert_redirect_to("/admin/multi-factor-authentication/challenge");
    let session = app
        .post("/admin/multi-factor-authentication/challenge")
        .with_cookies_from(&login)
        .json(json!({ "provider": "app", "code": app_authentication_code(&editor) }))
        .await;
    session.assert_redirect_to("/admin");
    let dashboard = app.get("/admin/forge").with_cookies_from(&session).await;
    assert!(!dashboard.assert_inertia().page().clear_history);

    let logout = app.post("/admin/logout").with_cookies_from(&session).await;
    logout.assert_redirect_to("/admin/login");
    let page = app.get("/admin/login").with_cookies_from(&logout).await;
    assert!(page.assert_inertia().page().clear_history);
    app.get("/admin/forge")
        .with_cookies_from(&logout)
        .await
        .assert_redirect_to("/admin/login");
    Ok(())
}
