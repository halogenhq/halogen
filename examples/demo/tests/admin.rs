use app::models::User;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

fn component(response: &TestResponse) -> String {
    response.assert_inertia().page().component.clone()
}

#[laravel::test]
async fn guests_are_sent_to_the_admin_login(app: Application) {
    app.get("/admin").await.assert_redirect_to("/admin/login");
    app.get("/admin/users")
        .header("accept", "application/json")
        .await
        .assert_status(401);

    let login = app.get("/admin/login").await;
    login.assert_ok();
    assert_eq!(component(&login), "Halogen/Auth/Login");
    let html = login.text();
    assert!(html.contains("/vendor/halogen/app.js?id="), "{html}");
    assert!(
        !html.contains("resources/js/app.tsx"),
        "host Vite tags leaked into the admin root view"
    );
    assert!(html.contains("<title data-inertia=\"title\">Admin</title>"), "{html}");
    assert!(html.contains("noindex"), "{html}");
}

#[laravel::test]
async fn the_host_pages_keep_their_own_inertia_stack(app: Application) {
    let home = app.get("/").await;
    home.assert_ok();
    let html = home.text();
    assert!(!html.contains("/vendor/halogen/"), "{html}");
    home.assert_inertia().missing("panel");
}

#[laravel::test]
async fn the_embedded_bundle_is_served(app: Application) {
    app.get("/vendor/halogen/app.js")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "javascript");
    app.get("/vendor/halogen/app.css")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "css");
}

#[laravel::test]
async fn users_log_in_through_the_panel(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/login")
        .json(json!({ "email": user.email, "password": "wrong" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    let login = app
        .post("/admin/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await;
    login.assert_redirect_to("/admin");
    app.get("/admin").with_cookies_from(&login).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn inertia_visits_use_the_panel_version(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let first = app.get("/admin").acting_as(&user).await;
    let version = first.assert_inertia().page().version.clone();
    assert!(version.contains("/vendor/halogen/app.js?id="));

    let visit = app
        .get("/admin/users")
        .acting_as(&user)
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .await;
    visit.assert_ok();
    assert_eq!(component(&visit), "Halogen/Resources/Index");
    visit
        .assert_inertia()
        .equals("panel.navigation.0.slug", "users")
        .equals("panel.navigation.0.v", 1)
        .equals("panel.loginField", "email")
        .equals("resource.v", 1)
        .equals("resource.form.components.0.component", "TextInput")
        .equals("resource.form.components.2.type", "password")
        .equals("auth.user.id", user.id)
        .missing("auth.user.password");

    app.get("/admin")
        .acting_as(&user)
        .header("x-inertia", "true")
        .header("x-inertia-version", "stale")
        .await
        .assert_status(409);
    Ok(())
}

#[laravel::test]
async fn cross_site_writes_need_a_csrf_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/admin/users")
        .acting_as(&user)
        .header("sec-fetch-site", "cross-site")
        .json(json!({}))
        .await
        .assert_status(419);
    Ok(())
}

#[laravel::test]
async fn unknown_resources_are_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/admin/nope").acting_as(&user).await.assert_status(404);
    let missing = app.get("/admin/users/424242/edit").acting_as(&user).await;
    missing.assert_status(404);
    assert_eq!(component(&missing), "Halogen/Error");
    missing.assert_inertia().equals("error.status", 404);
    app.get("/admin/a/b/c/d").acting_as(&user).await.assert_status(404);
    Ok(())
}

#[laravel::test]
async fn users_are_listed_with_search_sort_filter_and_pages(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { name: "Zelda", email: "zelda@example.com" }).await?;
    create!(User::factory() { name: "Ann", email: "ann@example.com" }).await?;
    create!(User::factory() { name: "Annie", email: "annie@example.com" }).await?;
    create!(User::factory().unverified() { name: "Anna", email: "anna@example.com" }).await?;

    let page = app
        .get("/admin/users?search=ann&sort=-name&per_page=2&page=1")
        .acting_as(&admin)
        .await;
    page.assert_inertia()
        .equals("records.total", 3)
        .equals("records.data.0.name", "Annie")
        .equals("records.data.1.name", "Anna")
        .missing("records.data.0.password")
        .equals("query.descending", true)
        .equals("canCreate", true);

    app.get("/admin/users?search=ann&filter%5Bverified%5D=0")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("records.total", 1)
        .equals("records.data.0.name", "Anna");

    app.get("/admin/users?sort=password")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("records.data.0.name", "Zelda");
    Ok(())
}

#[laravel::test]
async fn users_are_created_with_validation(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.post("/admin/users")
        .acting_as(&admin)
        .header("x-inertia", "true")
        .from("/admin/users/create")
        .json(json!({ "name": "", "email": "nope" }))
        .header("accept", "text/html, application/xhtml+xml")
        .await
        .assert_redirect_back_with_errors(&["name", "email", "password"]);

    app.post("/admin/users")
        .acting_as(&admin)
        .header("accept", "application/json")
        .json(json!({ "name": "Taken", "email": admin.email, "password": "secret123" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    app.post("/admin/users")
        .acting_as(&admin)
        .header("accept", "application/json")
        .json(json!({ "name": "Long", "email": "long@example.com", "password": "a".repeat(73) }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);

    app.post("/admin/users")
        .acting_as(&admin)
        .json(json!({
            "id": admin.id,
            "email_verified_at": "2026-01-01T00:00:00Z",
            "name": "Zed",
            "email": "zed@example.com",
            "password": "secret123",
        }))
        .await
        .assert_redirect_to("/admin/users");

    let zed = User::query()
        .filter(laravel::db::col("email").eq("zed@example.com"))
        .first_or_fail()
        .await?;
    assert_ne!(zed.id, admin.id);
    assert!(zed.email_verified_at.is_none(), "email_verified_at isn't a form field");
    assert!(laravel::hash::check("secret123", zed.password.as_ref()).await);
    app.assert_database_has(
        "users",
        json!({ "id": admin.id, "name": admin.name, "email": admin.email }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn users_are_updated_and_deleted_under_policy(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let other = User::factory().unverified().create().await?;

    let edit = app
        .get(format!("/admin/users/{}/edit", other.id))
        .acting_as(&admin)
        .await;
    assert_eq!(component(&edit), "Halogen/Resources/Edit");
    edit.assert_inertia()
        .equals("record.email", &other.email)
        .missing("record.password")
        .missing("record.remember_token");

    app.patch(format!("/admin/users/{}", other.id))
        .acting_as(&admin)
        .json(json!({
            "id": admin.id,
            "name": "Renamed",
            "email": other.email,
            "password": "",
            "email_verified_at": "2026-01-01T00:00:00Z",
        }))
        .await
        .assert_redirect_to("/admin/users");
    app.assert_database_has("users", json!({ "id": other.id, "name": "Renamed" }))
        .await;
    app.assert_database_has(
        "users",
        json!({ "id": admin.id, "name": admin.name, "email": admin.email }),
    )
    .await;
    let reloaded = User::find_or_fail(other.id).await?;
    assert!(
        laravel::hash::check("password", reloaded.password.as_ref()).await,
        "a blank password must keep the current one"
    );
    assert!(
        reloaded.email_verified_at.is_none(),
        "email_verified_at isn't a form field"
    );

    let denied = app
        .delete(format!("/admin/users/{}", admin.id))
        .acting_as(&admin)
        .from("/admin/users")
        .json(json!({}))
        .await;
    denied.assert_redirect_to("/admin/users");
    app.get("/admin/users")
        .acting_as(&admin)
        .with_cookies_from(&denied)
        .await
        .assert_inertia()
        .flash(
            "toast",
            json!({ "type": "error", "message": "You can't delete yourself." }),
        );
    app.assert_database_has("users", json!({ "id": admin.id })).await;
    app.delete(format!("/admin/users/{}", other.id))
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_redirect_to("/admin/users");
    app.assert_database_missing("users", json!({ "id": other.id })).await;
    app.delete("/admin/users/424242")
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn passwords_change_only_when_filled(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let other = User::factory().create().await?;
    let update = |password: &'static str| {
        app.patch(format!("/admin/users/{}", other.id))
            .acting_as(&admin)
            .header("accept", "application/json")
            .json(json!({ "name": other.name, "email": other.email, "password": password }))
    };

    let before = User::find_or_fail(other.id).await?.password;
    update("").await.assert_redirect_to("/admin/users");
    let after = User::find_or_fail(other.id).await?.password;
    assert_eq!(
        after.as_ref(),
        before.as_ref(),
        "a blank password keeps the stored hash"
    );

    update("short")
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);
    update("changed123").await.assert_redirect_to("/admin/users");
    let reloaded = User::find_or_fail(other.id).await?;
    assert!(laravel::hash::check("changed123", reloaded.password.as_ref()).await);
    Ok(())
}

#[laravel::test]
async fn creates_are_authorized_by_the_policy(app: Application) -> laravel::Result<()> {
    let viewer = create!(User::factory() { email: "viewer@readonly.test" }).await?;

    app.get("/admin/users")
        .acting_as(&viewer)
        .await
        .assert_inertia()
        .equals("canCreate", false);
    app.get("/admin/users/create")
        .acting_as(&viewer)
        .await
        .assert_forbidden();

    let denied = app
        .post("/admin/users")
        .acting_as(&viewer)
        .from("/admin/users")
        .json(json!({ "name": "New", "email": "new@example.com", "password": "secret123" }))
        .await;
    denied.assert_redirect_to("/admin/users");
    app.get("/admin/users")
        .acting_as(&viewer)
        .with_cookies_from(&denied)
        .await
        .assert_inertia()
        .flash(
            "toast",
            json!({ "type": "error", "message": "You can't create users." }),
        );
    app.assert_database_missing("users", json!({ "email": "new@example.com" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn updates_are_authorized_by_the_policy(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let locked = create!(User::factory() { name: "Locked", email: "kept@locked.test" }).await?;

    app.get(format!("/admin/users/{}/edit", locked.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    let denied = app
        .patch(format!("/admin/users/{}", locked.id))
        .acting_as(&admin)
        .from("/admin/users")
        .json(json!({ "name": "Changed", "email": "changed@example.com" }))
        .await;
    denied.assert_redirect_to("/admin/users");
    app.get("/admin/users")
        .acting_as(&admin)
        .with_cookies_from(&denied)
        .await
        .assert_inertia()
        .flash("toast", json!({ "type": "error", "message": "This user is locked." }));
    app.assert_database_has(
        "users",
        json!({ "id": locked.id, "name": "Locked", "email": "kept@locked.test" }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn only_users_the_access_policy_allows_enter_the_panel(app: Application) -> laravel::Result<()> {
    let outsider = User::factory().unverified().create().await?;

    app.get("/admin").acting_as(&outsider).await.assert_forbidden();
    app.post("/admin/login")
        .json(json!({ "email": outsider.email, "password": "password" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);
    Ok(())
}

#[laravel::test]
async fn logged_in_users_skip_the_login_page_and_return_to_the_intended_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/admin/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin");

    let guest = app.get("/admin/users").await;
    guest.assert_redirect_to("/admin/login");
    app.post("/admin/login")
        .with_cookies_from(&guest)
        .json(json!({ "email": user.email, "password": "password" }))
        .await
        .assert_redirect_to("/admin/users");
    Ok(())
}

#[laravel::test]
async fn logins_are_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    for _ in 0..5 {
        app.post("/admin/login")
            .json(json!({ "email": user.email, "password": "wrong" }))
            .await
            .assert_unprocessable();
    }
    app.post("/admin/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await
        .assert_status(429);
    Ok(())
}
