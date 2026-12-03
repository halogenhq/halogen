use app::admin::resources::{CategoryResource, PostResource, UserResource};
use app::models::{Category, Post, User};
use halogen::Status;
use halogen::action::{DeleteAction, DeleteBulkAction};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Map, Value};

#[laravel::test]
async fn guests_are_sent_to_the_admin_login(app: Application) {
    app.get("/admin").await.assert_redirect_to("/admin/login");
    app.halogen()
        .index::<UserResource>()
        .header("accept", "application/json")
        .await
        .assert_status(401);

    let login = app.get("/admin/login").await;
    login.assert_ok();
    login.assert_halogen().component("Halogen/Auth/Login");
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
async fn the_panel_shows_its_branding(app: Application) {
    let login = app.get("/admin/login").await;
    login
        .assert_halogen()
        .equals("panel.brandLogo", "/logo.svg")
        .equals("panel.darkModeBrandLogo", "/logo-dark.svg")
        .equals("panel.brandLogoHeight", "2rem");
    // The colors follow Halogen's stylesheet, so that they override its tokens.
    let html = login.text();
    let (stylesheet, favicon, colors) = (
        html.find("/vendor/halogen/app.css").unwrap(),
        html.find(r#"<link rel="icon" href="/favicon.ico">"#).unwrap(),
        html.find("<style>:root{--primary:oklch(0.488 0.243 264.376);").unwrap(),
    );
    assert!(stylesheet < favicon && favicon < colors, "{html}");
    assert!(
        html.contains(".dark{--primary:oklch(0.707 0.165 254.624);--sidebar-primary:oklch(0.707 0.165 254.624);"),
        "{html}"
    );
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
        .halogen()
        .index::<UserResource>()
        .acting_as(&user)
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .await;
    visit.assert_ok();
    let page = visit.assert_halogen();
    page.component("Halogen/Resources/Index")
        .resource("users")
        .equals("panel.navigation.0.items.0.url", "/admin/users")
        .equals("panel.loginField", "email")
        .equals("resource.v", 1)
        .equals("auth.user.id", user.id)
        .missing("auth.user.password");
    assert_eq!(page.form_field("name")["component"], "TextInput");
    assert_eq!(page.form_field("password")["type"], "password");

    app.get("/admin")
        .acting_as(&user)
        .header("x-inertia", "true")
        .header("x-inertia-version", "stale")
        .await
        .assert_status(409);
    Ok(())
}

#[laravel::test]
async fn shared_props_carry_no_form_or_table(app: Application) -> laravel::Result<()> {
    fn keys<'a>(value: &'a Value, found: &mut Vec<&'a str>) {
        match value {
            Value::Object(map) => {
                for (key, value) in map {
                    found.push(key);
                    keys(value, found);
                }
            }
            Value::Array(values) => values.iter().for_each(|value| keys(value, found)),
            _ => {}
        }
    }

    let admin = User::factory().create().await?;
    let dashboard = app.get("/admin").acting_as(&admin).await;
    let page = dashboard.assert_inertia();
    let shared = &page.page().metadata.shared_props;
    assert!(shared.contains(&"panel".to_owned()), "{shared:?}");
    // A deferred prop, such as the sidebar's badges, isn't on the page yet.
    for (prop, value) in shared.iter().filter_map(|prop| Some((prop, page.prop(prop)?))) {
        let mut found = Vec::new();
        keys(value, &mut found);
        assert!(
            !found.contains(&"form") && !found.contains(&"table"),
            "{prop}: {found:?}"
        );
    }
    page.equals("panel.brandName", "Admin")
        .has_count("panel.navigation", 3)
        .has_count("panel.navigation.0.items", 1)
        .equals("panel.navigation.0.items.0.label", "Users")
        .equals("panel.navigation.0.items.0.icon", "users")
        .missing("panel.navigation.0.label");
    Ok(())
}

#[laravel::test]
async fn a_visit_skips_the_schema_the_browser_already_has(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let index = app.halogen().index::<UserResource>().acting_as(&admin).await;
    let page = index.assert_halogen();
    let once = &page.page().metadata.once_props;
    let (key, state) = once
        .iter()
        .find(|(key, _)| key.starts_with("halogen.schema.users."))
        .expect("the schema is a once prop");
    assert_eq!(state.prop, "resource");

    let create = app
        .halogen()
        .create::<UserResource>()
        .acting_as(&admin)
        .header("x-inertia", "true")
        .header("x-inertia-version", &page.page().version)
        .header("x-inertia-except-once-props", key)
        .await;
    let create = create.assert_halogen();
    create.component("Halogen/Resources/Create").missing("resource");
    assert!(create.page().metadata.once_props.contains_key(key));

    app.halogen()
        .create::<UserResource>()
        .acting_as(&admin)
        .header("x-inertia", "true")
        .header("x-inertia-version", &page.page().version)
        .header("x-inertia-except-once-props", "halogen.schema.users.stale")
        .await
        .assert_halogen()
        .resource("users");
    Ok(())
}

#[laravel::test]
async fn cross_site_writes_need_a_csrf_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.halogen()
        .store::<UserResource>(FormData::new())
        .acting_as(&user)
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_status(419);
    Ok(())
}

#[laravel::test]
async fn unknown_resources_are_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/admin/nope").acting_as(&user).await.assert_status(404);
    let missing = app.halogen().edit::<UserResource>(424242).acting_as(&user).await;
    missing.assert_status(404);
    missing
        .assert_halogen()
        .component("Halogen/Error")
        .equals("error.status", 404);
    app.get("/admin/a/b/c/d").acting_as(&user).await.assert_status(404);
    Ok(())
}

#[laravel::test]
async fn users_are_listed_with_search_sort_filter_and_pages(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { name: "Zelda", email: "zelda@example.com" }).await?;
    let ann = create!(User::factory() { name: "Ann", email: "ann@example.com" }).await?;
    create!(User::factory() { name: "Annie", email: "annie@example.com" }).await?;
    let anna = create!(User::factory().unverified() { name: "Anna", email: "anna@example.com" }).await?;
    // Between "Anna" and "Ann" by name, so that "Ann" is on the second page of ten.
    for n in 0..9 {
        create!(User::factory() { name: format!("Ann {n}"), email: format!("ann{n}@example.com") }).await?;
    }

    app.halogen()
        .search("ann")
        .sort("-name")
        .query([("page", "1")])
        .index::<UserResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .resource("users")
        .assert_table_column_exists("email")
        .assert_table_filter_exists("verified")
        .assert_can_see_table_records([anna.id])
        .assert_can_not_see_table_records([ann.id, admin.id])
        .assert_count_table_records(12)
        .equals("records.data.0.name", "Annie")
        .equals("records.data.1.name", "Anna")
        .missing("records.data.0.password")
        .equals("query.descending", true)
        .equals("canCreate", true);

    app.halogen()
        .search("ann")
        .filter("verified", 0)
        .index::<UserResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([anna.id]);

    app.halogen()
        .sort("password")
        .index::<UserResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("records.data.0.name", "Zelda");
    Ok(())
}

#[laravel::test]
async fn users_are_created_with_validation(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.halogen()
        .store::<UserResource>(FormData::new().set(User::name, "").set(User::email, "nope"))
        .acting_as(&admin)
        .submitted_from("/admin/users/create")
        .await
        .assert_redirect_back_with_errors(&["name", "email", "password"]);

    app.halogen()
        .store::<UserResource>(
            FormData::new()
                .set(User::name, "Taken")
                .set(User::email, &admin.email)
                .set(User::password, "secret123"),
        )
        .acting_as(&admin)
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    app.halogen()
        .store::<UserResource>(
            FormData::new()
                .set(User::name, "Long")
                .set(User::email, "long@example.com")
                .set(User::password, "a".repeat(73)),
        )
        .acting_as(&admin)
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);

    app.halogen()
        .store_raw::<UserResource>(json!({
            "id": admin.id,
            "email_verified_at": "2026-01-01T00:00:00Z",
            "name": "Zed",
            "email": "zed@example.com",
            "password": "secret123",
        }))
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");

    let zed = User::first_where(User::email.eq("zed@example.com"))
        .await?
        .expect("zed was created");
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

    app.halogen()
        .edit::<UserResource>(other.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .resource("users")
        .equals("record.id", other.id)
        .equals("record.email", &other.email)
        .missing("record.password")
        .missing("record.remember_token");

    app.halogen()
        .update_raw::<UserResource>(
            other.id,
            json!({
                "id": admin.id,
                "name": "Renamed",
                "email": other.email,
                "password": "",
                "email_verified_at": "2026-01-01T00:00:00Z",
            }),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/users/{}/edit", other.id));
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

    // The policy denies it, so the row doesn't offer it: a forced request is forbidden.
    app.halogen()
        .call_action::<UserResource, DeleteAction>(admin.id, ())
        .acting_as(&admin)
        .from("/admin/users")
        .await
        .assert_forbidden();
    app.assert_database_has("users", json!({ "id": admin.id })).await;

    let deleted = app
        .halogen()
        .call_action::<UserResource, DeleteAction>(other.id, ())
        .acting_as(&admin)
        .await;
    deleted.assert_redirect_to("/admin/users");
    app.halogen()
        .index::<UserResource>()
        .acting_as(&admin)
        .with_cookies_from(&deleted)
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted.")
        .assert_can_not_see_table_records([other.id]);
    app.assert_database_missing("users", json!({ "id": other.id })).await;
    app.halogen()
        .call_action::<UserResource, DeleteAction>(424242, ())
        .acting_as(&admin)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn passwords_change_only_when_filled(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let other = User::factory().create().await?;
    let update = |password: &'static str| {
        app.halogen()
            .update::<UserResource>(
                other.id,
                FormData::new()
                    .set(User::name, &other.name)
                    .set(User::email, &other.email)
                    .set(User::password, password),
            )
            .acting_as(&admin)
    };

    let before = User::find_or_fail(other.id).await?.password;
    update("")
        .await
        .assert_redirect_to(format!("/admin/users/{}/edit", other.id));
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
    update("changed123")
        .await
        .assert_redirect_to(format!("/admin/users/{}/edit", other.id));
    let reloaded = User::find_or_fail(other.id).await?;
    assert!(laravel::hash::check("changed123", reloaded.password.as_ref()).await);
    Ok(())
}

#[laravel::test]
async fn creates_are_authorized_by_the_policy(app: Application) -> laravel::Result<()> {
    let viewer = create!(User::factory() { email: "viewer@readonly.test" }).await?;

    app.halogen()
        .index::<UserResource>()
        .acting_as(&viewer)
        .await
        .assert_halogen()
        .equals("canCreate", false);
    app.halogen()
        .create::<UserResource>()
        .acting_as(&viewer)
        .await
        .assert_forbidden();

    let denied = app
        .halogen()
        .store::<UserResource>(
            FormData::new()
                .set(User::name, "New")
                .set(User::email, "new@example.com")
                .set(User::password, "secret123"),
        )
        .acting_as(&viewer)
        .from("/admin/users")
        .await;
    denied.assert_redirect_to("/admin/users");
    app.halogen()
        .index::<UserResource>()
        .acting_as(&viewer)
        .with_cookies_from(&denied)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "You can't create users.");
    app.assert_database_missing("users", json!({ "email": "new@example.com" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn updates_are_authorized_by_the_policy(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let locked = create!(User::factory() { name: "Locked", email: "kept@locked.test" }).await?;

    app.halogen()
        .edit::<UserResource>(locked.id)
        .acting_as(&admin)
        .await
        .assert_forbidden();

    let denied = app
        .halogen()
        .update::<UserResource>(
            locked.id,
            FormData::new()
                .set(User::name, "Changed")
                .set(User::email, "changed@example.com"),
        )
        .acting_as(&admin)
        .from("/admin/users")
        .await;
    denied.assert_redirect_to("/admin/users");
    app.halogen()
        .index::<UserResource>()
        .acting_as(&admin)
        .with_cookies_from(&denied)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "This user is locked.");
    app.assert_database_has(
        "users",
        json!({ "id": locked.id, "name": "Locked", "email": "kept@locked.test" }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn only_users_the_access_policy_allows_enter_the_panel(app: Application) -> laravel::Result<()> {
    let outsider = create!(User::factory() { email: "olga@outsider.test" }).await?;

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

    let guest = app.halogen().index::<UserResource>().await;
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
    let admin = User::factory().create().await?;
    let tips = create!(Post::factory().published() { user: &admin, title: "Rust tips" }).await?;
    let traps = create!(Post::factory() { user: &admin, title: "Rust traps" }).await?;
    let laravel = create!(Post::factory() { user: &admin, title: "Laravel" }).await?;

    app.halogen()
        .search("rust")
        .sort("-title")
        .index::<PostResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .resource("posts")
        .assert_table_column_exists("title")
        .assert_form_field_exists("user_id")
        .equals("panel.navigation.1.items.0.label", "Posts")
        .equals("panel.navigation.1.items.0.url", "/admin/posts")
        .equals("panel.navigation.1.items.0.icon", "newspaper")
        .equals("panel.navigation.1.items.0.activePattern", "/admin/posts*")
        .equals("resource.modelLabel", "post")
        .equals("resource.pluralModelLabel", "posts")
        .equals("resource.recordTitleAttribute", "title")
        .assert_count_table_records(2)
        .assert_can_see_table_records([tips.id, traps.id])
        .assert_can_not_see_table_records([laravel.id])
        .missing("records.total")
        .equals("records.data.0.title", "Rust traps")
        .equals("records.data.0.slug", "rust-traps")
        .equals("records.data.1.title", "Rust tips");

    app.halogen()
        .filter("published", 1)
        .index::<PostResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([tips.id]);

    app.halogen()
        .filter("scheduled", 0)
        .sort("slug")
        .index::<PostResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_count_table_records(2)
        .equals("records.data.0.title", "Rust traps");
    Ok(())
}

#[laravel::test]
async fn posts_are_created_through_the_model_hooks_and_events(app: Application) -> laravel::Result<()> {
    use laravel::model::Created;

    let author = User::factory().create().await?;
    let events = laravel::event::fake();

    app.halogen()
        .store_raw::<PostResource>(json!({
            "id": 4242,
            "user_id": author.id.to_string(),
            "title": "Hello World",
            "slug": "not-from-input",
            "body": "First",
            "published": true,
            "published_at": "2026-12-02T10:00:00Z",
        }))
        .acting_as(&author)
        .follow_redirects()
        .await
        .assert_halogen()
        .resource("posts")
        .assert_notified(Status::Success, "Created.")
        .assert_has_no_form_errors();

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

    app.halogen()
        .store::<PostResource>(FormData::new().set(Post::body, "No title"))
        .acting_as(&author)
        .submitted_from("/admin/posts/create")
        .await
        .assert_redirect_back_with_errors(&["user_id", "title"]);

    app.halogen()
        .store_raw::<PostResource>(json!({ "user_id": "nope", "title": "Typed" }))
        .acting_as(&author)
        .await
        .assert_unprocessable()
        .assert_invalid(&["user_id"]);
    app.halogen()
        .store_raw::<PostResource>(json!({ "user_id": author.id, "title": "Typed", "published": "yes" }))
        .acting_as(&author)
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
    use laravel::model::Updated;

    let author = User::factory().create().await?;
    let other = User::factory().create().await?;
    let post = create!(Post::factory() { user: &author, title: "Old title", body: "Kept" }).await?;

    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .equals("record.id", post.id)
        .equals("record.title", "Old title");

    let events = laravel::event::fake();
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "New title")
                .set(Post::slug, "ignored")
                .set(Post::published_at, None),
        )
        .acting_as(&author)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Saved.");
    let updated = Post::find_or_fail(post.id).await?;
    assert_eq!(updated.slug, "new-title", "the updating hook rewrites the slug");
    assert_eq!(updated.body.as_deref(), Some("Kept"), "a missing field keeps its value");
    events.assert_dispatched_where::<Updated<Post>>(|event| event.changes.has(Post::title));

    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "New title")
                .set(Post::body, None),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert_eq!(
        Post::find_or_fail(post.id).await?.body,
        None,
        "null clears a nullable column"
    );

    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&other)
        .await
        .assert_forbidden();
    let denied = app
        .halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::user_id, other.id)
                .set(Post::title, "Hijacked"),
        )
        .acting_as(&other)
        .from("/admin/posts")
        .await;
    denied.assert_redirect_to("/admin/posts");
    app.halogen()
        .index::<PostResource>()
        .acting_as(&other)
        .with_cookies_from(&denied)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "You can only edit your own posts.");
    app.assert_database_has("posts", json!({ "id": post.id, "title": "New title" }))
        .await;
    app.halogen()
        .edit::<PostResource>("not-a-key")
        .acting_as(&author)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn posts_are_deleted_record_by_record_under_policy(app: Application) -> laravel::Result<()> {
    use halogen::Resource;
    use laravel::model::Deleted;

    let admin = User::factory().create().await?;
    let published = create!(Post::factory().published() { user: &admin }).await?;
    let draft = create!(Post::factory() { user: &admin }).await?;

    app.halogen()
        .call_action::<PostResource, DeleteAction>(published.id, ())
        .acting_as(&admin)
        .from("/admin/posts")
        .await
        .assert_forbidden()
        .assert_see("Unpublish the post before deleting it.");
    app.assert_database_has("posts", json!({ "id": published.id })).await;
    app.halogen()
        .call_action::<PostResource, DeleteAction>(draft.id, ())
        .acting_as(&admin)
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
    let outcome = PostResource::new()
        .run_bulk_action(&admin, "delete", &keys, Map::new(), &[], true)
        .await?;
    assert_eq!(
        (outcome.total, outcome.succeeded, outcome.failed),
        (5, 2, 0),
        "the published post and the bad keys are skipped"
    );
    events.assert_dispatched_times::<Deleted<Post>>(2);
    app.assert_database_has("posts", json!({ "id": published.id })).await;
    app.assert_database_missing("posts", json!({ "id": drafts[1].id }))
        .await;
    Ok(())
}

#[laravel::test]
async fn authors_cannot_delete_each_others_drafts(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let draft = create!(Post::factory() { user: &bob }).await?;

    app.halogen()
        .call_action::<PostResource, DeleteAction>(draft.id, ())
        .acting_as(&ann)
        .from("/admin/posts")
        .await
        .assert_forbidden();

    let panel = app.halogen();
    for request in [
        panel.call_bulk_action::<PostResource, DeleteBulkAction>([draft.id], ()),
        panel.call_bulk_action_on_matching::<PostResource, DeleteBulkAction>(()),
    ] {
        request
            .acting_as(&ann)
            .from("/admin/posts")
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Danger, "Deleted 0, skipped 1.");
    }
    app.assert_database_has("posts", json!({ "id": draft.id })).await;
    Ok(())
}

#[laravel::test]
async fn posts_belong_to_the_user_who_writes_them(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let other = User::factory().create().await?;
    for (user_id, title) in [(other.id, "Impersonated"), (424242, "Orphan")] {
        app.halogen()
            .store::<PostResource>(FormData::new().set(Post::user_id, user_id).set(Post::title, title))
            .acting_as(&author)
            .await
            .assert_unprocessable()
            .assert_invalid(&["user_id"]);
        app.assert_database_missing("posts", json!({ "title": title })).await;
    }

    let post = create!(Post::factory() { user: &author }).await?;
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::user_id, other.id)
                .set(Post::title, "Reassigned"),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    let post = Post::find_or_fail(post.id).await?;
    assert_eq!(post.title, "Reassigned");
    assert_eq!(post.user_id, author.id, "an edit can't hand the post to someone else");
    Ok(())
}

#[laravel::test]
async fn forms_carry_their_defaults_and_client_hints(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let posts = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    posts.component("Halogen/Resources/Create").resource("posts");
    assert_eq!(posts.form_field("user_id")["hiddenOn"], json!(["edit"]));
    assert_eq!(posts.form_field("title")["maxLength"], 255);
    assert_eq!(posts.form_field("status")["default"], "draft");
    assert_eq!(posts.form_field("published")["component"], "Toggle");
    assert_eq!(posts.form_field("published")["default"], false);
    let users = app
        .halogen()
        .create::<UserResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    assert_eq!(users.form_field("email")["type"], "email");
    let password = users.form_field("password");
    assert_eq!(password["required"], false);
    assert_eq!(password["requiredOn"], json!(["create"]));
    assert_eq!(password["minLength"], 8);

    // What the renderer submits: the select's value as text, the toggle's default, and null for
    // empty nullable inputs.
    app.halogen()
        .store_raw::<PostResource>(json!({
            "user_id": admin.id.to_string(),
            "title": "From the form",
            "body": null,
            "published": false,
            "published_at": null,
        }))
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("posts", json!({ "title": "From the form", "published": false }))
        .await;
    Ok(())
}

#[laravel::test]
async fn categories_are_found_by_their_slug(app: Application) -> laravel::Result<()> {
    use halogen::Resource;

    let admin = User::factory().create().await?;
    let news = Category::create().name("News").slug("news").await?;

    app.halogen()
        .index::<CategoryResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("resource.recordRouteKeyName", "slug")
        .assert_can_see_table_records(["news"]);
    app.halogen()
        .edit::<CategoryResource>("news")
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("record.slug", "news")
        .equals("record.name", "News");
    app.halogen()
        .edit::<CategoryResource>(news.id)
        .acting_as(&admin)
        .await
        .assert_not_found();

    app.halogen()
        .update::<CategoryResource>(
            "news",
            FormData::new()
                .set(Category::name, "Latest news")
                .set(Category::slug, "news"),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/categories/news/edit");
    app.assert_database_has("categories", json!({ "id": news.id, "name": "Latest news" }))
        .await;
    app.halogen()
        .call_action::<CategoryResource, DeleteAction>("news", ())
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/categories");
    app.assert_database_missing("categories", json!({ "id": news.id }))
        .await;

    let first = Category::create().name("First").slug("first").await?;
    Category::create().name("Second").slug("second").await?;
    let keys = ["first", "second", "missing", &first.id.to_string()].map(str::to_owned);
    let outcome = CategoryResource::new()
        .run_bulk_action(&admin, "delete", &keys, Map::new(), &[], true)
        .await?;
    assert_eq!(outcome.succeeded, 2, "records are found by slug, not by id");
    Ok(())
}

#[laravel::test]
async fn categories_need_a_unique_slug_and_an_existing_parent(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let news = Category::create().name("News").slug("news").await?;

    let invalid = [
        (json!({ "name": "Copy", "slug": "news" }), "slug"),
        (
            json!({ "name": "Orphan", "slug": "orphan", "parent_id": 424242 }),
            "parent_id",
        ),
    ];
    for (input, field) in invalid {
        app.halogen()
            .store_raw::<CategoryResource>(input)
            .acting_as(&admin)
            .await
            .assert_unprocessable()
            .assert_invalid(&[field]);
    }
    app.assert_database_missing("categories", json!({ "slug": "orphan" }))
        .await;

    for (slug, parent) in [("child", Some(news.id)), ("top", None)] {
        app.halogen()
            .store::<CategoryResource>(
                FormData::new()
                    .set(Category::name, slug)
                    .set(Category::slug, slug)
                    .set(Category::parent_id, parent),
            )
            .acting_as(&admin)
            .await
            .assert_redirect_contains("/edit");
    }
    app.assert_database_has("categories", json!({ "slug": "child", "parent_id": news.id }))
        .await;
    app.assert_database_has("categories", json!({ "slug": "top", "parent_id": null }))
        .await;
    Ok(())
}

#[laravel::test]
async fn posts_are_bulk_deleted_under_policy(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let published = create!(Post::factory().published() { user: &admin, title: "Rust tips" }).await?;
    let drafts = Post::factory().for_(Post::user, &admin).count(2).create().await?;

    let response = app
        .halogen()
        .call_bulk_action::<PostResource, DeleteBulkAction>(
            [published.id, drafts[0].id, drafts[1].id, drafts[1].id, 424242],
            (),
        )
        .acting_as(&admin)
        .from("/admin/posts?page=2")
        .await;
    response.assert_redirect_to("/admin/posts?page=2");
    app.halogen()
        .index::<PostResource>()
        .acting_as(&admin)
        .with_cookies_from(&response)
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Deleted 2, skipped 2.")
        .assert_can_see_table_records([published.id])
        .assert_can_not_see_table_records([drafts[0].id]);
    app.assert_database_has("posts", json!({ "id": published.id })).await;
    app.assert_database_missing("posts", json!({ "id": drafts[0].id }))
        .await;

    // With `all`, the search and filters of the query string pick the records, and `keys` is ignored.
    let rust = create!(Post::factory() { user: &admin, title: "Rust traps" }).await?;
    let laravel = create!(Post::factory() { user: &admin, title: "Laravel" }).await?;
    let response = app
        .post("/admin/posts/bulk-actions/delete?search=rust&sort=-title&page=3")
        .acting_as(&admin)
        .from("/admin/posts")
        .json(json!({ "all": true, "keys": [laravel.id.to_string()] }))
        .await;
    response.assert_redirect_to("/admin/posts");
    app.halogen()
        .index::<PostResource>()
        .acting_as(&admin)
        .with_cookies_from(&response)
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Deleted 1, skipped 1.")
        .assert_can_not_see_table_records([rust.id])
        .assert_can_see_table_records([laravel.id, published.id]);

    app.halogen()
        .call_bulk_action::<PostResource, DeleteBulkAction>([published.id], ())
        .acting_as(&admin)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Deleted 0, skipped 1.");
    for url in [
        "/admin/missing/bulk-actions/delete",
        "/admin/posts/bulk-actions/archive",
    ] {
        app.post(url)
            .acting_as(&admin)
            .json(json!({ "keys": [] }))
            .await
            .assert_not_found();
    }
    Ok(())
}

#[laravel::test]
async fn pages_hold_ten_records_unless_asked_for_an_offered_size(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    for (asked, per_page) in [
        (None, 10),
        (Some(25), 25),
        (Some(100), 100),
        (Some(7), 10),
        (Some(500), 10),
        (Some(0), 10),
    ] {
        app.halogen()
            .query(asked.map(|asked| ("per_page", asked)))
            .index::<UserResource>()
            .acting_as(&admin)
            .await
            .assert_halogen()
            .equals("records.per_page", per_page);
    }
    Ok(())
}

#[laravel::test]
async fn all_matching_posts_are_bulk_deleted_across_pages(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    Post::factory().for_(Post::user, &admin).count(105).create().await?;
    let published = create!(Post::factory().published() { user: &admin }).await?;

    app.halogen()
        .call_bulk_action_on_matching::<PostResource, DeleteBulkAction>(())
        .acting_as(&admin)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Deleted 105, skipped 1.")
        .assert_count_table_records(1)
        .assert_can_see_table_records([published.id]);
    Ok(())
}

#[laravel::test]
async fn cursor_paginated_tables_page_by_cursor(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    for (name, slug) in [("Beta", "beta"), ("Alpha", "alpha"), ("Gamma", "gamma")] {
        Category::create().name(name).slug(slug).await?;
    }
    // Between "Beta" and "Gamma" by name, so that "Gamma" is on the second page of ten.
    for n in 1..=8 {
        Category::create()
            .name(format!("Delta {n}"))
            .slug(format!("delta-{n}"))
            .await?;
    }
    let page = |cursor: Option<String>| {
        app.halogen()
            .sort("name")
            .query(cursor.map(|cursor| ("cursor", cursor)))
            .index::<CategoryResource>()
            .acting_as(&admin)
    };
    let cursor = |page: &AssertableHalogenPage, path: &str| {
        page.prop(path).and_then(|cursor| cursor.as_str()).map(str::to_owned)
    };

    let first = page(None).await.assert_halogen();
    first
        .has_count("records.data", 10)
        .assert_can_see_table_records(["alpha", "beta"])
        .equals("records.data.0.name", "Alpha")
        .equals("records.prev_cursor", json!(null))
        .missing("records.total");

    let second = page(cursor(&first, "records.next_cursor")).await.assert_halogen();
    second
        .has_count("records.data", 1)
        .assert_can_see_table_records(["gamma"])
        .equals("records.next_cursor", json!(null));

    page(cursor(&second, "records.prev_cursor"))
        .await
        .assert_halogen()
        .has_count("records.data", 10)
        .equals("records.data.0.name", "Alpha");
    Ok(())
}

#[laravel::test]
async fn posts_are_filtered_by_their_author(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let by_ann = create!(Post::factory() { user: &ann, title: "By Ann" }).await?;
    let by_bob = create!(Post::factory() { user: &bob, title: "By Bob" }).await?;

    app.halogen()
        .filter("user", bob.id)
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .equals("resource.table.filters.2.component", "SelectFilter")
        .equals("resource.table.filters.2.name", "user")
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
        .assert_count_table_records(1)
        .assert_can_see_table_records([by_bob.id])
        .assert_can_not_see_table_records([by_ann.id]);

    app.halogen()
        .filter("user", "nobody")
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .assert_count_table_records(2);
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
    let admin = User::factory().create().await?;
    for n in 0..105 {
        Category::create()
            .name(format!("Category {n}"))
            .slug(format!("category-{n}"))
            .await?;
    }
    let first = app.halogen().index::<CategoryResource>().acting_as(&admin).await;
    let cursor = first
        .assert_halogen()
        .prop("records.next_cursor")
        .and_then(|cursor| cursor.as_str())
        .expect("a next page")
        .to_owned();

    app.halogen()
        .query([("cursor", cursor)])
        .call_bulk_action_on_matching::<CategoryResource, DeleteBulkAction>(())
        .acting_as(&admin)
        .from("/admin/categories")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted 105.")
        .assert_count_table_records(0);
    Ok(())
}

#[laravel::test]
async fn bulk_deletions_are_scoped_by_filters_and_skip_bad_keys(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let anns = Post::factory().for_(Post::user, &ann).count(2).create().await?;
    Post::factory().for_(Post::user, &bob).count(2).create().await?;

    app.halogen()
        .filter("user", bob.id)
        .call_bulk_action_on_matching::<PostResource, DeleteBulkAction>(())
        .acting_as(&bob)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted 2.")
        .assert_count_table_records(2);

    app.halogen()
        .call_bulk_action::<PostResource, DeleteBulkAction>(
            ["abc".to_owned(), "4.2".to_owned(), anns[0].id.to_string()],
            (),
        )
        .acting_as(&ann)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Deleted 1, skipped 2.")
        .assert_can_not_see_table_records([anns[0].id])
        .assert_can_see_table_records([anns[1].id]);
    app.assert_database_missing("posts", json!({ "id": anns[0].id })).await;
    app.assert_database_has("posts", json!({ "id": anns[1].id })).await;
    Ok(())
}

#[laravel::test]
async fn bulk_deletions_of_all_records_need_view_any(app: Application) -> laravel::Result<()> {
    let outsider = create!(User::factory() { email: "outsider@posts-only.test" }).await?;
    Category::create().name("News").slug("news").await?;

    app.halogen()
        .call_bulk_action_on_matching::<CategoryResource, DeleteBulkAction>(())
        .acting_as(&outsider)
        .await
        .assert_forbidden();
    app.assert_database_has("categories", json!({ "slug": "news" })).await;
    Ok(())
}

#[laravel::test]
async fn bulk_deletions_are_capped(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let other = User::factory().create().await?;

    app.halogen()
        .call_bulk_action::<UserResource, DeleteBulkAction>((1_000_001..=1_001_000).chain([other.id]), ())
        .acting_as(&admin)
        .from("/admin/users")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Select at most 1000 records at once.");
    app.assert_database_has("users", json!({ "id": other.id })).await;
    Ok(())
}

#[laravel::test]
async fn a_failing_delete_is_skipped_and_the_rest_go_through(app: Application) -> laravel::Result<()> {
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

    app.halogen()
        .call_bulk_action::<CategoryResource, DeleteBulkAction>([&locked.slug, &open.slug], ())
        .acting_as(&admin)
        .from("/admin/categories")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Deleted 1, skipped 1.")
        .assert_can_see_table_records(["locked"])
        .assert_can_not_see_table_records(["open"]);
    app.assert_database_has("categories", json!({ "slug": "locked" })).await;
    app.assert_database_missing("categories", json!({ "slug": "open" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn records_that_sort_alike_appear_on_exactly_one_page(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { name: "Same" }).await?;
    let mut expected = vec![admin.id];
    for _ in 0..24 {
        expected.push(create!(User::factory() { name: "Same" }).await?.id);
    }
    let ids = |page: &AssertableHalogenPage| -> Vec<i64> {
        let records = page.prop("records.data").and_then(|records| records.as_array());
        records
            .into_iter()
            .flatten()
            .map(|record| record["id"].as_i64().unwrap())
            .collect()
    };

    let mut seen = Vec::new();
    for page in 1..=3 {
        let response = app
            .halogen()
            .sort("name")
            .query([("page", page)])
            .index::<UserResource>()
            .acting_as(&admin)
            .await;
        seen.extend(ids(&response.assert_halogen()));
    }
    seen.sort();
    assert_eq!(seen, expected);

    let mut expected = Vec::new();
    for _ in 0..25 {
        expected.push(create!(Post::factory() { user: &admin, title: "Same" }).await?.id);
    }
    let mut seen = Vec::new();
    let mut cursor = String::new();
    loop {
        let page = app
            .halogen()
            .sort("-title")
            .query([("cursor", &cursor)])
            .index::<PostResource>()
            .acting_as(&admin)
            .await
            .assert_halogen();
        seen.extend(ids(&page));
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
            form.components((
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

#[laravel::test]
async fn a_delete_from_the_list_keeps_its_search_filters_and_page(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let posts = Post::factory().for_(Post::user, &admin).count(4).create().await?;
    let list = "/admin/posts?search=a&filter%5Bpublished%5D=0&page=2";

    let delete = |post: &Post, from: &str| {
        app.halogen()
            .call_action::<PostResource, DeleteAction>(post.id, ())
            .acting_as(&admin)
            .from(from)
    };
    delete(&posts[0], list).await.assert_redirect_to(list);
    delete(&posts[1], &format!("http://localhost{list}"))
        .await
        .assert_redirect_to(list);
    // The redirect stays on the panel's own list, whatever origin the `Referer` names.
    delete(&posts[2], &format!("https://elsewhere.test{list}"))
        .await
        .assert_redirect_to(list);

    // From the record's own page, the list starts afresh rather than going back to the deleted record.
    delete(&posts[3], &app.halogen().edit_url::<PostResource>(posts[3].id))
        .await
        .assert_redirect_to("/admin/posts");
    for post in &posts {
        app.assert_database_missing("posts", json!({ "id": post.id })).await;
    }
    Ok(())
}
