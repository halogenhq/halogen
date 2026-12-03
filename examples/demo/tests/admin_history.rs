use app::admin::resources::{PostResource, UserResource};
use app::models::{Post, User};
use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn pages_share_only_the_panel_user(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Tess", email: "tess@example.com", api_token: "tok_secret" }).await?;

    let page = app
        .halogen()
        .index::<UserResource>()
        .acting_as(&user)
        .await
        .assert_halogen();
    page.equals(
        "auth.user",
        json!({ "id": user.id, "name": "Tess", "email": "tess@example.com", "avatarUrl": null }),
    );

    app.get("/admin/login")
        .await
        .assert_halogen()
        .equals("auth.user", Value::Null);
    Ok(())
}

#[laravel::test]
async fn panel_pages_are_encrypted_in_the_history(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = create!(Post::factory() { user: &user }).await?;

    let index = app.halogen().index::<PostResource>().acting_as(&user).await;
    assert!(index.assert_inertia().page().encrypt_history);
    let edit = app.halogen().edit::<PostResource>(post.id).acting_as(&user).await;
    assert!(edit.assert_inertia().page().encrypt_history);
    assert!(app.get("/admin/login").await.assert_inertia().page().encrypt_history);
    Ok(())
}

#[laravel::test]
async fn logging_out_clears_the_history(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let login = app
        .post("/admin/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await;
    login.assert_redirect_to("/admin");
    let dashboard = app.get("/admin").with_cookies_from(&login).await;
    assert!(!dashboard.assert_inertia().page().clear_history);

    let logout = app.post("/admin/logout").with_cookies_from(&login).await;
    logout.assert_redirect_to("/admin/login");
    let page = app.get("/admin/login").with_cookies_from(&logout).await;
    assert!(page.assert_inertia().page().clear_history);
    app.get("/admin")
        .with_cookies_from(&logout)
        .await
        .assert_redirect_to("/admin/login");
    Ok(())
}

#[laravel::test]
async fn the_edit_page_offers_delete_where_the_policy_allows(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let draft = create!(Post::factory() { user: &user }).await?;
    let published = create!(Post::factory().published() { user: &user }).await?;

    app.halogen()
        .edit::<PostResource>(draft.id)
        .acting_as(&user)
        .await
        .assert_halogen()
        .equals("headerActions.0.name", "delete")
        .assert_record_action_visible::<DeleteAction>(draft.id);
    app.halogen()
        .edit::<PostResource>(published.id)
        .acting_as(&user)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<DeleteAction>(published.id);
    Ok(())
}
