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

#[laravel::test]
async fn posts_are_listed_with_search_sort_and_filters(app: Application) -> laravel::Result<()> {
    use app::models::Post;

    let admin = User::factory().create().await?;
    create!(Post::factory().published() { user: &admin, title: "Rust tips" }).await?;
    create!(Post::factory() { user: &admin, title: "Rust traps" }).await?;
    create!(Post::factory() { user: &admin, title: "Laravel" }).await?;

    let page = app.get("/admin/posts?search=rust&sort=-title").acting_as(&admin).await;
    assert_eq!(component(&page), "Halogen/Resources/Index");
    page.assert_inertia()
        .equals("panel.navigation.1.slug", "posts")
        .equals("panel.navigation.1.navigationLabel", "Posts")
        .equals("panel.navigation.1.navigationIcon", "newspaper")
        .equals("resource.modelLabel", "post")
        .equals("resource.pluralModelLabel", "posts")
        .equals("resource.recordTitleAttribute", "title")
        .equals("resource.form.components.0.name", "user_id")
        .has_count("records.data", 2)
        .missing("records.total")
        .equals("records.data.0.title", "Rust traps")
        .equals("records.data.0.slug", "rust-traps")
        .equals("records.data.1.title", "Rust tips");

    app.get("/admin/posts?filter%5Bpublished%5D=1")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("records.data", 1)
        .equals("records.data.0.title", "Rust tips");

    app.get("/admin/posts?filter%5Bscheduled%5D=0&sort=slug")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("records.data", 2)
        .equals("records.data.0.title", "Rust traps");
    Ok(())
}

#[laravel::test]
async fn posts_are_created_through_the_model_hooks_and_events(app: Application) -> laravel::Result<()> {
    use app::models::Post;
    use laravel::model::Created;

    let author = User::factory().create().await?;
    let events = laravel::event::fake();

    app.post("/admin/posts")
        .acting_as(&author)
        .json(json!({
            "id": 4242,
            "user_id": author.id.to_string(),
            "title": "Hello World",
            "slug": "not-from-input",
            "body": "First",
            "published": true,
            "published_at": "2026-12-02T10:00:00Z",
        }))
        .await
        .assert_redirect_to("/admin/posts");

    let post = Post::first_where(Post::title.eq("Hello World"))
        .await?
        .expect("the post was created");
    assert_ne!(post.id, 4242, "id isn't a form field");
    assert_eq!(post.slug, "hello-world", "the creating hook sets the slug");
    assert_eq!(post.user_id, author.id);
    assert!(post.published && post.published_at.is_some());
    events.assert_dispatched_where::<Created<Post>>(|event| event.model.id == post.id);
    Ok(())
}

#[laravel::test]
async fn posts_are_validated_before_anything_is_written(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&author)
        .header("x-inertia", "true")
        .from("/admin/posts/create")
        .json(json!({ "body": "No title" }))
        .header("accept", "text/html, application/xhtml+xml")
        .await
        .assert_redirect_back_with_errors(&["user_id", "title"]);

    app.post("/admin/posts")
        .acting_as(&author)
        .header("accept", "application/json")
        .json(json!({ "user_id": "nope", "title": "Typed" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["user_id"]);
    app.post("/admin/posts")
        .acting_as(&author)
        .header("accept", "application/json")
        .json(json!({ "user_id": author.id, "title": "Typed", "published": "yes" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["published"]);

    app.assert_database_missing("posts", json!({ "title": "Typed" })).await;
    app.assert_database_missing("posts", json!({ "body": "No title" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn posts_are_updated_through_the_model_hooks_under_policy(app: Application) -> laravel::Result<()> {
    use app::models::Post;
    use laravel::model::Updated;

    let author = User::factory().create().await?;
    let other = User::factory().create().await?;
    let post = create!(Post::factory() { user: &author, title: "Old title", body: "Kept" }).await?;

    let edit = app
        .get(format!("/admin/posts/{}/edit", post.id))
        .acting_as(&author)
        .await;
    assert_eq!(component(&edit), "Halogen/Resources/Edit");
    edit.assert_inertia().equals("record.title", "Old title");

    let events = laravel::event::fake();
    app.patch(format!("/admin/posts/{}", post.id))
        .acting_as(&author)
        .json(json!({ "user_id": author.id, "title": "New title", "slug": "ignored", "published_at": null }))
        .await
        .assert_redirect_to("/admin/posts");
    let updated = Post::find_or_fail(post.id).await?;
    assert_eq!(updated.slug, "new-title", "the updating hook rewrites the slug");
    assert_eq!(updated.body.as_deref(), Some("Kept"), "a missing field keeps its value");
    events.assert_dispatched_where::<Updated<Post>>(|event| event.changes.has(Post::title));

    app.patch(format!("/admin/posts/{}", post.id))
        .acting_as(&author)
        .json(json!({ "user_id": author.id, "title": "New title", "body": null }))
        .await
        .assert_redirect_to("/admin/posts");
    assert_eq!(
        Post::find_or_fail(post.id).await?.body,
        None,
        "null clears a nullable column"
    );

    app.get(format!("/admin/posts/{}/edit", post.id))
        .acting_as(&other)
        .await
        .assert_forbidden();
    let denied = app
        .patch(format!("/admin/posts/{}", post.id))
        .acting_as(&other)
        .from("/admin/posts")
        .json(json!({ "user_id": other.id, "title": "Hijacked" }))
        .await;
    denied.assert_redirect_to("/admin/posts");
    app.get("/admin/posts")
        .acting_as(&other)
        .with_cookies_from(&denied)
        .await
        .assert_inertia()
        .flash(
            "toast",
            json!({ "type": "error", "message": "You can only edit your own posts." }),
        );
    app.assert_database_has("posts", json!({ "id": post.id, "title": "New title" }))
        .await;
    app.get("/admin/posts/not-a-key/edit")
        .acting_as(&author)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn posts_are_created_only_when_the_policy_allows(app: Application) -> laravel::Result<()> {
    let viewer = create!(User::factory() { email: "viewer@readonly.test" }).await?;

    app.get("/admin/posts")
        .acting_as(&viewer)
        .await
        .assert_inertia()
        .equals("canCreate", false);
    let denied = app
        .post("/admin/posts")
        .acting_as(&viewer)
        .from("/admin/posts")
        .json(json!({ "user_id": viewer.id, "title": "Denied" }))
        .await;
    denied.assert_redirect_to("/admin/posts");
    app.get("/admin/posts")
        .acting_as(&viewer)
        .with_cookies_from(&denied)
        .await
        .assert_inertia()
        .flash(
            "toast",
            json!({ "type": "error", "message": "You can't create posts." }),
        );
    app.assert_database_missing("posts", json!({ "title": "Denied" })).await;
    Ok(())
}

#[laravel::test]
async fn posts_are_deleted_record_by_record_under_policy(app: Application) -> laravel::Result<()> {
    use app::admin::resources::PostResource;
    use app::models::Post;
    use halogen::Resource;
    use laravel::model::Deleted;

    let admin = User::factory().create().await?;
    let published = create!(Post::factory().published() { user: &admin }).await?;
    let draft = create!(Post::factory() { user: &admin }).await?;

    let denied = app
        .delete(format!("/admin/posts/{}", published.id))
        .acting_as(&admin)
        .from("/admin/posts")
        .json(json!({}))
        .await;
    denied.assert_redirect_to("/admin/posts");
    app.get("/admin/posts")
        .acting_as(&admin)
        .with_cookies_from(&denied)
        .await
        .assert_inertia()
        .flash(
            "toast",
            json!({ "type": "error", "message": "Unpublish the post before deleting it." }),
        );
    app.delete(format!("/admin/posts/{}", draft.id))
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_redirect_to("/admin/posts");
    app.assert_database_missing("posts", json!({ "id": draft.id })).await;

    let drafts = Post::factory().for_(Post::user, &admin).count(2).create().await?;
    let events = laravel::event::fake();
    let keys: Vec<String> = [published.id, drafts[0].id, drafts[1].id, 424242]
        .iter()
        .map(ToString::to_string)
        .chain(["not-a-key".to_owned()])
        .collect();
    let deleted = PostResource::new().destroy_many(&admin, &keys).await?;
    assert_eq!(deleted, 2, "the published post and the bad keys are skipped");
    events.assert_dispatched_times::<Deleted<Post>>(2);
    app.assert_database_has("posts", json!({ "id": published.id })).await;
    app.assert_database_missing("posts", json!({ "id": drafts[1].id }))
        .await;
    Ok(())
}

#[laravel::test]
async fn authors_cannot_delete_each_others_drafts(app: Application) -> laravel::Result<()> {
    use app::models::Post;

    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let draft = create!(Post::factory() { user: &bob }).await?;

    let denied = app
        .delete(format!("/admin/posts/{}", draft.id))
        .acting_as(&ann)
        .from("/admin/posts")
        .json(json!({}))
        .await;
    denied.assert_redirect_to("/admin/posts");
    app.get("/admin/posts")
        .acting_as(&ann)
        .with_cookies_from(&denied)
        .await
        .assert_inertia()
        .flash(
            "toast",
            json!({ "type": "error", "message": "You can only delete your own posts." }),
        );

    for body in [json!({ "keys": [draft.id.to_string()] }), json!({ "all": true })] {
        let denied = app
            .post("/admin/posts/bulk-deletions")
            .acting_as(&ann)
            .from("/admin/posts")
            .json(body)
            .await;
        app.get("/admin/posts")
            .acting_as(&ann)
            .with_cookies_from(&denied)
            .await
            .assert_inertia()
            .flash("toast", json!({ "type": "error", "message": "Deleted 0, skipped 1." }));
    }
    app.assert_database_has("posts", json!({ "id": draft.id })).await;
    Ok(())
}

#[laravel::test]
async fn posts_belong_to_the_user_who_writes_them(app: Application) -> laravel::Result<()> {
    use app::models::Post;

    let author = User::factory().create().await?;
    let other = User::factory().create().await?;
    for (user_id, title) in [(json!(other.id), "Impersonated"), (json!(424242), "Orphan")] {
        app.post("/admin/posts")
            .acting_as(&author)
            .header("accept", "application/json")
            .json(json!({ "user_id": user_id, "title": title }))
            .await
            .assert_unprocessable()
            .assert_invalid(&["user_id"]);
        app.assert_database_missing("posts", json!({ "title": title })).await;
    }

    let post = create!(Post::factory() { user: &author }).await?;
    app.patch(format!("/admin/posts/{}", post.id))
        .acting_as(&author)
        .json(json!({ "user_id": other.id, "title": "Reassigned" }))
        .await
        .assert_redirect_to("/admin/posts");
    let post = Post::find_or_fail(post.id).await?;
    assert_eq!(post.title, "Reassigned");
    assert_eq!(post.user_id, author.id, "an edit can't hand the post to someone else");
    Ok(())
}

#[laravel::test]
async fn forms_carry_their_defaults_and_client_hints(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.get("/admin/posts/create")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("resource.form.components.0.hiddenOn", json!(["edit"]))
        .equals("resource.form.components.1.maxLength", 255)
        .equals("resource.form.components.2.default", "draft")
        .equals("resource.form.components.5.component", "Toggle")
        .equals("resource.form.components.5.default", false);
    app.get("/admin/users/create")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("resource.form.components.1.type", "email")
        .equals("resource.form.components.2.required", false)
        .equals("resource.form.components.2.requiredOn", json!(["create"]))
        .equals("resource.form.components.2.minLength", 8);

    // What the renderer submits: the select's value as text, the toggle's default, and null for
    // empty nullable inputs.
    app.post("/admin/posts")
        .acting_as(&admin)
        .json(json!({
            "user_id": admin.id.to_string(),
            "title": "From the form",
            "body": null,
            "published": false,
            "published_at": null,
        }))
        .await
        .assert_redirect_to("/admin/posts");
    app.assert_database_has("posts", json!({ "title": "From the form", "published": false }))
        .await;
    Ok(())
}

#[laravel::test]
async fn categories_are_found_by_their_slug(app: Application) -> laravel::Result<()> {
    use app::admin::resources::CategoryResource;
    use app::models::Category;
    use halogen::Resource;

    let admin = User::factory().create().await?;
    let news = Category::create().name("News").slug("news").await?;

    app.get("/admin/categories")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("resource.recordRouteKeyName", "slug")
        .equals("records.data.0.slug", "news");
    app.get("/admin/categories/news/edit")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("record.name", "News");
    app.get(format!("/admin/categories/{}/edit", news.id))
        .acting_as(&admin)
        .await
        .assert_not_found();

    app.patch("/admin/categories/news")
        .acting_as(&admin)
        .json(json!({ "name": "Latest news", "slug": "news" }))
        .await
        .assert_redirect_to("/admin/categories");
    app.assert_database_has("categories", json!({ "id": news.id, "name": "Latest news" }))
        .await;
    app.delete("/admin/categories/news")
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_redirect_to("/admin/categories");
    app.assert_database_missing("categories", json!({ "id": news.id }))
        .await;

    let first = Category::create().name("First").slug("first").await?;
    Category::create().name("Second").slug("second").await?;
    let keys = ["first", "second", "missing", &first.id.to_string()].map(str::to_owned);
    let deleted = CategoryResource::new().destroy_many(&admin, &keys).await?;
    assert_eq!(deleted, 2, "records are found by slug, not by id");
    Ok(())
}

#[laravel::test]
async fn categories_need_a_unique_slug_and_an_existing_parent(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let news = app::models::Category::create().name("News").slug("news").await?;

    let invalid = [
        (json!({ "name": "Copy", "slug": "news" }), "slug"),
        (
            json!({ "name": "Orphan", "slug": "orphan", "parent_id": 424242 }),
            "parent_id",
        ),
    ];
    for (input, field) in invalid {
        app.post("/admin/categories")
            .acting_as(&admin)
            .header("accept", "application/json")
            .json(input)
            .await
            .assert_unprocessable()
            .assert_invalid(&[field]);
    }
    app.assert_database_missing("categories", json!({ "slug": "orphan" }))
        .await;

    for (slug, parent) in [("child", json!(news.id.to_string())), ("top", json!(null))] {
        app.post("/admin/categories")
            .acting_as(&admin)
            .json(json!({ "name": slug, "slug": slug, "parent_id": parent }))
            .await
            .assert_redirect_to("/admin/categories");
    }
    app.assert_database_has("categories", json!({ "slug": "child", "parent_id": news.id }))
        .await;
    app.assert_database_has("categories", json!({ "slug": "top", "parent_id": null }))
        .await;
    Ok(())
}

#[laravel::test]
async fn posts_are_bulk_deleted_under_policy(app: Application) -> laravel::Result<()> {
    use app::models::Post;

    let admin = User::factory().create().await?;
    let published = create!(Post::factory().published() { user: &admin, title: "Rust tips" }).await?;
    let drafts = Post::factory().for_(Post::user, &admin).count(2).create().await?;
    let keys = [published.id, drafts[0].id, drafts[1].id, drafts[1].id, 424242].map(|id| id.to_string());

    let response = app
        .post("/admin/posts/bulk-deletions")
        .acting_as(&admin)
        .from("/admin/posts?page=2")
        .json(json!({ "keys": keys }))
        .await;
    response.assert_redirect_to("/admin/posts?page=2");
    app.get("/admin/posts")
        .acting_as(&admin)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .flash(
            "toast",
            json!({ "type": "success", "message": "Deleted 2, skipped 2." }),
        );
    app.assert_database_has("posts", json!({ "id": published.id })).await;
    app.assert_database_missing("posts", json!({ "id": drafts[0].id }))
        .await;

    let rust = create!(Post::factory() { user: &admin, title: "Rust traps" }).await?;
    let laravel = create!(Post::factory() { user: &admin, title: "Laravel" }).await?;
    let response = app
        .post("/admin/posts/bulk-deletions?search=rust&sort=-title&page=3")
        .acting_as(&admin)
        .from("/admin/posts")
        .json(json!({ "all": true, "keys": [laravel.id.to_string()] }))
        .await;
    response.assert_redirect_to("/admin/posts");
    app.get("/admin/posts")
        .acting_as(&admin)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .flash(
            "toast",
            json!({ "type": "success", "message": "Deleted 1, skipped 1." }),
        );
    app.assert_database_missing("posts", json!({ "id": rust.id })).await;
    app.assert_database_has("posts", json!({ "id": laravel.id })).await;
    app.assert_database_has("posts", json!({ "id": published.id })).await;

    let denied = app
        .post("/admin/posts/bulk-deletions")
        .acting_as(&admin)
        .from("/admin/posts")
        .json(json!({ "keys": [published.id.to_string()] }))
        .await;
    app.get("/admin/posts")
        .acting_as(&admin)
        .with_cookies_from(&denied)
        .await
        .assert_inertia()
        .flash("toast", json!({ "type": "error", "message": "Deleted 0, skipped 1." }));
    app.post("/admin/missing/bulk-deletions")
        .acting_as(&admin)
        .json(json!({ "keys": [] }))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn pages_hold_ten_records_unless_asked_and_at_most_a_hundred(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    for (query, per_page) in [
        ("", 10),
        ("?per_page=25", 25),
        ("?per_page=500", 100),
        ("?per_page=0", 1),
    ] {
        app.get(format!("/admin/users{query}"))
            .acting_as(&admin)
            .await
            .assert_inertia()
            .equals("records.per_page", per_page);
    }
    Ok(())
}

#[laravel::test]
async fn all_matching_posts_are_bulk_deleted_across_pages(app: Application) -> laravel::Result<()> {
    use app::models::Post;

    let admin = User::factory().create().await?;
    Post::factory().for_(Post::user, &admin).count(105).create().await?;
    let published = create!(Post::factory().published() { user: &admin }).await?;

    let response = app
        .post("/admin/posts/bulk-deletions")
        .acting_as(&admin)
        .from("/admin/posts")
        .json(json!({ "all": true }))
        .await;
    app.get("/admin/posts")
        .acting_as(&admin)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .flash(
            "toast",
            json!({ "type": "success", "message": "Deleted 105, skipped 1." }),
        )
        .has_count("records.data", 1)
        .equals("records.data.0.id", published.id);
    Ok(())
}

#[laravel::test]
async fn cursor_paginated_tables_page_by_cursor(app: Application) -> laravel::Result<()> {
    use app::models::Category;

    let admin = User::factory().create().await?;
    for (name, slug) in [("Beta", "beta"), ("Alpha", "alpha"), ("Gamma", "gamma")] {
        Category::create().name(name).slug(slug).await?;
    }
    let cursor = |response: &TestResponse, path: &str| {
        let page = response.assert_inertia();
        page.prop(path).and_then(|cursor| cursor.as_str()).unwrap().to_owned()
    };

    let first = app
        .get("/admin/categories?sort=name&per_page=2")
        .acting_as(&admin)
        .await;
    first
        .assert_inertia()
        .has_count("records.data", 2)
        .equals("records.data.0.name", "Alpha")
        .equals("records.data.1.name", "Beta")
        .equals("records.prev_cursor", json!(null))
        .missing("records.total");

    let next = cursor(&first, "records.next_cursor");
    let second = app
        .get(format!("/admin/categories?sort=name&per_page=2&cursor={next}"))
        .acting_as(&admin)
        .await;
    second
        .assert_inertia()
        .has_count("records.data", 1)
        .equals("records.data.0.name", "Gamma")
        .equals("records.next_cursor", json!(null));

    let previous = cursor(&second, "records.prev_cursor");
    app.get(format!("/admin/categories?sort=name&per_page=2&cursor={previous}"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("records.data", 2)
        .equals("records.data.0.name", "Alpha");
    Ok(())
}

#[laravel::test]
async fn posts_are_filtered_by_their_author(app: Application) -> laravel::Result<()> {
    use app::models::Post;

    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    create!(Post::factory() { user: &ann, title: "By Ann" }).await?;
    create!(Post::factory() { user: &bob, title: "By Bob" }).await?;

    app.get(format!("/admin/posts?filter%5Buser_id%5D={}", bob.id))
        .acting_as(&ann)
        .await
        .assert_inertia()
        .equals("resource.table.filters.2.component", "SelectFilter")
        .equals("resource.table.filters.2.name", "user_id")
        .equals("resource.table.filters.2.label", "Author")
        .equals("resource.table.filters.2.relationship.titleAttribute", "name")
        .equals(
            &format!("resource.table.filters.2.options.{}", ann.id),
            ann.name.as_str(),
        )
        .equals(
            &format!("resource.table.filters.2.options.{}", bob.id),
            bob.name.as_str(),
        )
        .has_count("records.data", 1)
        .equals("records.data.0.title", "By Bob");

    app.get("/admin/posts?filter%5Buser_id%5D=nobody")
        .acting_as(&ann)
        .await
        .assert_inertia()
        .has_count("records.data", 2);
    Ok(())
}

#[laravel::test]
async fn the_versioned_entry_loads_hashed_chunks(app: Application) {
    let html = app.get("/admin/login").await.text();
    let start = html.find("/vendor/halogen/app.js?id=").expect("a versioned app.js");
    let entry = &html[start..start + html[start..].find('"').expect("a closing quote")];

    let facade = app.get(entry).await;
    facade
        .assert_ok()
        .assert_header_contains("content-type", "javascript")
        .assert_header_contains("cache-control", "immutable");
    let body = facade.text();
    let start = body.find("assets/app-").expect("app.js imports the hashed shell chunk");
    let chunk = &body[start..start + body[start..].find(".js").expect("a .js chunk") + 3];

    app.get(format!("/vendor/halogen/{chunk}"))
        .await
        .assert_ok()
        .assert_header_contains("content-type", "javascript");
}

#[laravel::test]
async fn all_matching_records_of_a_cursor_table_are_bulk_deleted(app: Application) -> laravel::Result<()> {
    use app::models::Category;

    let admin = User::factory().create().await?;
    for n in 0..105 {
        Category::create()
            .name(format!("Category {n}"))
            .slug(format!("category-{n}"))
            .await?;
    }
    let first = app.get("/admin/categories?per_page=2").acting_as(&admin).await;
    let cursor = first
        .assert_inertia()
        .prop("records.next_cursor")
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned();

    let response = app
        .post(format!("/admin/categories/bulk-deletions?cursor={cursor}"))
        .acting_as(&admin)
        .from("/admin/categories")
        .json(json!({ "all": true }))
        .await;
    app.get("/admin/categories")
        .acting_as(&admin)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .flash("toast", json!({ "type": "success", "message": "Deleted 105." }))
        .has_count("records.data", 0);
    Ok(())
}

#[laravel::test]
async fn bulk_deletions_are_scoped_by_filters_and_skip_bad_keys(app: Application) -> laravel::Result<()> {
    use app::models::Post;

    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let anns = Post::factory().for_(Post::user, &ann).count(2).create().await?;
    Post::factory().for_(Post::user, &bob).count(2).create().await?;

    let response = app
        .post(format!("/admin/posts/bulk-deletions?filter%5Buser_id%5D={}", bob.id))
        .acting_as(&bob)
        .from("/admin/posts")
        .json(json!({ "all": true }))
        .await;
    app.get("/admin/posts")
        .acting_as(&bob)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .flash("toast", json!({ "type": "success", "message": "Deleted 2." }))
        .has_count("records.data", 2);

    let response = app
        .post("/admin/posts/bulk-deletions")
        .acting_as(&ann)
        .from("/admin/posts")
        .json(json!({ "keys": ["abc", "4.2", anns[0].id.to_string()] }))
        .await;
    app.get("/admin/posts")
        .acting_as(&ann)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .flash(
            "toast",
            json!({ "type": "success", "message": "Deleted 1, skipped 2." }),
        );
    app.assert_database_missing("posts", json!({ "id": anns[0].id })).await;
    app.assert_database_has("posts", json!({ "id": anns[1].id })).await;
    Ok(())
}

#[laravel::test]
async fn bulk_deletions_of_all_records_need_view_any(app: Application) -> laravel::Result<()> {
    use app::models::Category;

    let admin = User::factory().create().await?;
    let outsider = create!(User::factory() { email: "outsider@posts-only.test" }).await?;
    Category::create().name("News").slug("news").await?;
    let _ = admin;

    app.post("/admin/categories/bulk-deletions")
        .acting_as(&outsider)
        .json(json!({ "all": true }))
        .await
        .assert_forbidden();
    app.assert_database_has("categories", json!({ "slug": "news" })).await;
    Ok(())
}

#[laravel::test]
async fn bulk_deletions_are_capped(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let keys: Vec<String> = (1..=1001).map(|key| key.to_string()).collect();

    app.post("/admin/users/bulk-deletions")
        .acting_as(&admin)
        .json(json!({ "keys": keys }))
        .await
        .assert_unprocessable();
    Ok(())
}

#[laravel::test]
async fn a_failing_delete_is_skipped_and_the_rest_go_through(app: Application) -> laravel::Result<()> {
    use app::models::Category;
    use laravel::db;

    let admin = User::factory().create().await?;
    let locked = Category::create().name("Locked").slug("locked").await?;
    let open = Category::create().name("Open").slug("open").await?;
    db::query!(
        "CREATE FUNCTION keep_locked_categories() RETURNS trigger AS $$
         BEGIN
             IF OLD.slug = 'locked' THEN RAISE EXCEPTION 'locked'; END IF;
             RETURN OLD;
         END;
         $$ LANGUAGE plpgsql;
         CREATE TRIGGER keep_locked_categories BEFORE DELETE ON categories
             FOR EACH ROW EXECUTE FUNCTION keep_locked_categories();"
    )
    .unprepared()
    .await?;

    let response = app
        .post("/admin/categories/bulk-deletions")
        .acting_as(&admin)
        .from("/admin/categories")
        .json(json!({ "keys": [locked.slug, open.slug] }))
        .await;
    app.get("/admin/categories")
        .acting_as(&admin)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .flash(
            "toast",
            json!({ "type": "success", "message": "Deleted 1, skipped 1." }),
        );
    app.assert_database_has("categories", json!({ "slug": "locked" })).await;
    app.assert_database_missing("categories", json!({ "slug": "open" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn a_page_past_the_last_shows_the_last_page(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    User::factory().count(11).create().await?;

    app.get("/admin/users?page=9")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("records.current_page", 2)
        .has_count("records.data", 2);
    Ok(())
}

#[laravel::test]
async fn records_that_sort_alike_appear_on_exactly_one_page(app: Application) -> laravel::Result<()> {
    use app::models::Post;

    let admin = create!(User::factory() { name: "Same" }).await?;
    let mut expected = vec![admin.id];
    for _ in 0..4 {
        expected.push(create!(User::factory() { name: "Same" }).await?.id);
    }

    let mut seen = Vec::new();
    for page in 1..=3 {
        let response = app
            .get(format!("/admin/users?sort=name&per_page=2&page={page}"))
            .acting_as(&admin)
            .await;
        let records = response.assert_inertia().prop("records.data").unwrap().clone();
        seen.extend(
            records
                .as_array()
                .unwrap()
                .iter()
                .map(|user| user["id"].as_i64().unwrap()),
        );
    }
    seen.sort();
    assert_eq!(seen, expected);

    let mut expected = Vec::new();
    for _ in 0..5 {
        expected.push(create!(Post::factory() { user: &admin, title: "Same" }).await?.id);
    }
    let mut seen = Vec::new();
    let mut cursor = String::new();
    loop {
        let response = app
            .get(format!("/admin/posts?sort=-title&per_page=2&cursor={cursor}"))
            .acting_as(&admin)
            .await;
        let page = response.assert_inertia();
        let records = page.prop("records.data").unwrap().clone();
        seen.extend(
            records
                .as_array()
                .unwrap()
                .iter()
                .map(|post| post["id"].as_i64().unwrap()),
        );
        match page.prop("records.next_cursor").and_then(|next| next.as_str()) {
            Some(next) => cursor = next.to_owned(),
            None => break,
        }
    }
    seen.sort();
    assert_eq!(seen, expected);
    Ok(())
}

mod nullable_sort {
    use app::models::{Category, CategoryPolicy, User};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    #[halogen::resource(model = Category, policy = CategoryPolicy, user = User, slug = "category-trees")]
    impl CategoryTreeResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.schema((
                TextInput::new(Category::name).required(),
                TextInput::new(Category::slug).required(),
            ))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table
                .columns((
                    TextColumn::new(Category::name),
                    TextColumn::new(Category::parent_id).sortable(),
                ))
                .cursor_paginate()
        }
    }

    #[test]
    #[should_panic(expected = "CategoryTreeResource can't sort by `parent_id`")]
    fn cursor_tables_refuse_to_sort_by_a_nullable_column() {
        CategoryTreeResource::new();
    }
}
