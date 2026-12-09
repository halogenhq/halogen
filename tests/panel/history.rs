//! What a page shares of the staff member, the history that the browser encrypts and a logout
//! clears, and the edit page's Delete where the policy allows it.

use app::admin::resources::StaffResource;
use app::models::{Role, User};
use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::ActingAsStaff;
use crate::support::{forge, pass_challenge, staff};

#[laravel::test]
async fn pages_share_only_the_panel_user(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let tess =
        create!(User::factory().has(User::publications, &forge).author() { name: "Tess", email: "tess@example.com", api_token: "tok_secret" }).await?;

    app.halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_staff(&tess)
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
        .acting_as_staff(&admin)
        .await;
    assert!(index.assert_inertia().page().encrypt_history);
    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<StaffResource>(colleague.id)
        .acting_as_staff(&admin)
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
    let session = pass_challenge(&app, &login, &editor).await;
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

#[laravel::test]
async fn the_edit_page_offers_delete_where_the_policy_allows(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let colleague = staff(Role::Editor).await?;

    app.halogen()
        .tenant(&forge)
        .edit::<StaffResource>(colleague.id)
        .acting_as_staff(&admin)
        .await
        .assert_halogen()
        .equals("headerActions.0.name", "view")
        .equals("headerActions.1.name", "delete")
        .assert_record_action_visible::<DeleteAction>(colleague.id);
    // Nobody deletes themselves.
    app.halogen()
        .tenant(&forge)
        .edit::<StaffResource>(admin.id)
        .acting_as_staff(&admin)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<DeleteAction>(admin.id);
    Ok(())
}
