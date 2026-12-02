use app::models::{Category, Post, User};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, civil};
use serde_json::Value;

/// The form field named `name` on a create or edit page.
fn field(page: &TestResponse, name: &str) -> Value {
    page.assert_inertia()
        .prop("resource.form.components")
        .and_then(Value::as_array)
        .and_then(|components| components.iter().find(|component| component["name"] == name))
        .cloned()
        .unwrap_or_else(|| panic!("the form has a `{name}` field"))
}

/// An Inertia form submission, which a validation error redirects back with the error bag.
macro_rules! submit {
    ($request:expr, $from:expr, $input:expr) => {
        $request
            .header("x-inertia", "true")
            .from($from)
            .json($input)
            // After `json`, which asks for JSON.
            .header("accept", "text/html, application/xhtml+xml")
    };
}

#[laravel::test]
async fn text_inputs_hint_and_validate_their_variants(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let posts = app.get("/admin/posts/create").acting_as(&admin).await;
    let title = field(&posts, "title");
    assert_eq!(title["component"], "TextInput");
    assert_eq!(title["required"], true);
    assert_eq!(title["maxLength"], 255);
    assert!(title.get("type").is_none());
    let users = app.get("/admin/users/create").acting_as(&admin).await;
    assert_eq!(field(&users, "email")["type"], "email");
    assert_eq!(field(&users, "password")["type"], "password");
    let categories = app.get("/admin/categories/create").acting_as(&admin).await;
    let slug = field(&categories, "slug");
    assert_eq!(slug["prefix"], "/categories/");
    assert!(slug.get("suffix").is_none());

    let too_long = submit!(
        app.post("/admin/posts").acting_as(&admin),
        "/admin/posts/create",
        json!({ "user_id": admin.id.to_string(), "title": "x".repeat(256) })
    )
    .await;
    too_long
        .assert_redirect_back_with_errors(&["title"])
        .assert_invalid_messages(&[("title", "255")]);
    app.get("/admin/posts/create")
        .acting_as(&admin)
        .with_cookies_from(&too_long)
        .await
        .assert_inertia()
        .has("errors.title");
    app.post("/admin/users")
        .acting_as(&admin)
        .header("accept", "application/json")
        .json(json!({ "name": "Ann", "email": "not-an-email", "password": "secret123" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    app.post("/admin/posts")
        .acting_as(&admin)
        .json(json!({ "user_id": admin.id.to_string(), "title": "x".repeat(255) }))
        .await
        .assert_redirect_to("/admin/posts");
    assert!(Post::first_where(Post::title.eq("x".repeat(255))).await?.is_some());
    // The prefix is shown, not stored.
    app.post("/admin/categories")
        .acting_as(&admin)
        .json(json!({ "name": "Guides", "slug": "guides" }))
        .await
        .assert_redirect_to("/admin/categories");
    app.assert_database_has("categories", json!({ "slug": "guides" })).await;
    Ok(())
}

#[laravel::test]
async fn textarea_writes_a_nullable_text_column(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let body = field(&app.get("/admin/posts/create").acting_as(&author).await, "body");
    assert_eq!(body["component"], "Textarea");
    assert_eq!(body["nullable"], true);
    assert_eq!(body["maxLength"], 5_000);
    assert_eq!(body["columnSpan"], "full");
    assert_eq!(body["rows"], 6);
    assert_eq!(body["autosize"], true);

    app.post("/admin/posts")
        .acting_as(&author)
        .json(json!({ "user_id": author.id, "title": "Lines", "body": "First line\nSecond line" }))
        .await
        .assert_redirect_to("/admin/posts");
    let post = Post::first_where(Post::title.eq("Lines"))
        .await?
        .expect("the post was created");
    assert_eq!(post.body.as_deref(), Some("First line\nSecond line"));

    submit!(
        app.post("/admin/posts").acting_as(&author),
        "/admin/posts/create",
        json!({ "user_id": author.id, "title": "Too long", "body": "x".repeat(5_001) })
    )
    .await
    .assert_redirect_back_with_errors(&["body"]);
    app.assert_database_missing("posts", json!({ "title": "Too long" }))
        .await;

    let post = create!(Post::factory() { user: &author, title: "Cleared", body: "Gone soon" }).await?;
    app.patch(format!("/admin/posts/{}", post.id))
        .acting_as(&author)
        .json(json!({ "user_id": author.id, "title": "Cleared", "body": null }))
        .await
        .assert_redirect_to("/admin/posts");
    assert_eq!(Post::find_or_fail(post.id).await?.body, None);
    Ok(())
}

#[laravel::test]
async fn selects_write_one_of_their_options_or_several(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app.get("/admin/posts/create").acting_as(&author).await;
    let status = field(&create, "status");
    assert_eq!(status["component"], "Select");
    assert_eq!(
        status["options"],
        json!([
            { "value": "draft", "label": "Draft" },
            { "value": "review", "label": "In review" },
            { "value": "published", "label": "Published" },
        ])
    );
    assert_eq!(status["default"], "draft");
    assert!(status.get("multiple").is_none() && status.get("nullable").is_none());
    let tags = field(&create, "tags");
    assert_eq!(tags["options"][0], json!({ "value": "rust", "label": "Rust" }));
    assert_eq!((&tags["multiple"], &tags["searchable"]), (&json!(true), &json!(true)));
    assert_eq!(tags["default"], json!([]));

    app.post("/admin/posts")
        .acting_as(&author)
        .json(json!({ "user_id": author.id, "title": "Defaults" }))
        .await
        .assert_redirect_to("/admin/posts");
    let post = Post::first_where(Post::title.eq("Defaults")).await?.expect("created");
    assert_eq!((post.status.as_str(), post.tags.0.len()), ("draft", 0));

    app.post("/admin/posts")
        .acting_as(&author)
        .json(json!({ "user_id": author.id, "title": "Tagged", "status": "review", "tags": ["rust", "react"] }))
        .await
        .assert_redirect_to("/admin/posts");
    let post = Post::first_where(Post::title.eq("Tagged")).await?.expect("created");
    assert_eq!(post.status, "review");
    assert_eq!(post.tags.0, ["rust", "react"]);

    let edit = format!("/admin/posts/{}/edit", post.id);
    app.get(&edit)
        .acting_as(&author)
        .await
        .assert_inertia()
        .equals("record.status", "review")
        .equals("record.tags", json!(["rust", "react"]));
    let invalid = [
        (json!({ "status": "archived" }), "status"),
        (json!({ "status": null }), "status"),
        (json!({ "tags": ["rust", "java"] }), "tags"),
        (json!({ "tags": "rust" }), "tags"),
    ];
    for (input, name) in invalid {
        let mut input = input;
        input["title"] = json!("Tagged");
        let rejected = submit!(
            app.patch(format!("/admin/posts/{}", post.id)).acting_as(&author),
            &edit,
            input
        )
        .await;
        rejected.assert_redirect_back_with_errors(&[name]);
        app.get(&edit)
            .acting_as(&author)
            .with_cookies_from(&rejected)
            .await
            .assert_inertia()
            .has(&format!("errors.{name}"));
    }
    let post = Post::find_or_fail(post.id).await?;
    assert_eq!((post.status.as_str(), post.tags.0.len()), ("review", 2));

    app.patch(format!("/admin/posts/{}", post.id))
        .acting_as(&author)
        .json(json!({ "title": "Tagged", "tags": [] }))
        .await
        .assert_redirect_to("/admin/posts");
    assert!(
        Post::find_or_fail(post.id).await?.tags.0.is_empty(),
        "a cleared select writes []"
    );
    Ok(())
}

#[laravel::test]
async fn toggles_write_booleans_and_reject_anything_else(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let published = field(&app.get("/admin/posts/create").acting_as(&author).await, "published");
    assert_eq!(published["component"], "Toggle");
    assert_eq!(published["label"], "Published");
    assert_eq!(published["required"], false);
    assert_eq!(published["default"], false);
    assert_eq!(published["onLabel"], "Visible on the site");
    assert_eq!(published["offLabel"], "Hidden");

    app.post("/admin/posts")
        .acting_as(&author)
        .json(json!({ "user_id": author.id.to_string(), "title": "Switched on", "published": true }))
        .await
        .assert_redirect_to("/admin/posts");
    app.assert_database_has("posts", json!({ "title": "Switched on", "published": true }))
        .await;

    let post = create!(Post::factory().published() { user: &author }).await?;
    app.get(format!("/admin/posts/{}/edit", post.id))
        .acting_as(&author)
        .await
        .assert_inertia()
        .equals("record.published", true);
    app.patch(format!("/admin/posts/{}", post.id))
        .acting_as(&author)
        .json(json!({ "user_id": author.id, "title": post.title, "published": false }))
        .await
        .assert_redirect_to("/admin/posts");
    assert!(!Post::find_or_fail(post.id).await?.published);

    for invalid in [json!("on"), json!(1), json!(null)] {
        submit!(
            app.post("/admin/posts").acting_as(&author),
            "/admin/posts/create",
            json!({ "user_id": author.id, "title": "Not a boolean", "published": invalid })
        )
        .await
        .assert_redirect_back_with_errors(&["published"]);
    }
    app.assert_database_missing("posts", json!({ "title": "Not a boolean" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn date_time_pickers_read_and_write_iso_strings(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app.get("/admin/posts/create").acting_as(&author).await;
    let picker = field(&create, "published_at");
    assert_eq!(picker["component"], "DateTimePicker");
    assert_eq!(picker["label"], "Published at");
    assert_eq!(picker["required"], false);
    assert!(picker.get("withoutTime").is_none());

    app.post("/admin/posts")
        .acting_as(&author)
        .json(json!({ "user_id": author.id, "title": "Scheduled", "published_at": "2026-12-02T17:30:00+07:00" }))
        .await
        .assert_redirect_to("/admin/posts");
    let post = Post::first_where(Post::title.eq("Scheduled"))
        .await?
        .expect("the post was created");
    let at: Timestamp = "2026-12-02T10:30:00Z".parse().expect("a valid timestamp");
    assert_eq!(post.published_at, Some(at), "the offset is kept as the same instant");

    app.get(format!("/admin/posts/{}/edit", post.id))
        .acting_as(&author)
        .await
        .assert_inertia()
        .equals("record.published_at", "2026-12-02T10:30:00Z");

    for local in ["2026-12-02T10:30", "2026-12-02 10:30:00", "tomorrow"] {
        app.patch(format!("/admin/posts/{}", post.id))
            .acting_as(&author)
            .header("accept", "application/json")
            .json(json!({ "user_id": author.id, "title": "Scheduled", "published_at": local }))
            .await
            .assert_unprocessable()
            .assert_invalid(&["published_at"]);
    }
    let edit = format!("/admin/posts/{}/edit", post.id);
    submit!(
        app.patch(format!("/admin/posts/{}", post.id)).acting_as(&author),
        &edit,
        json!({ "user_id": author.id, "title": "Scheduled", "published_at": "2026-12-02T10:30" })
    )
    .await
    .assert_redirect_back_with_errors(&["published_at"]);
    assert_eq!(Post::find_or_fail(post.id).await?.published_at, Some(at));

    app.patch(format!("/admin/posts/{}", post.id))
        .acting_as(&author)
        .json(json!({ "user_id": author.id, "title": "Scheduled", "published_at": null }))
        .await
        .assert_redirect_to("/admin/posts");
    assert_eq!(
        Post::find_or_fail(post.id).await?.published_at,
        None,
        "null clears the column"
    );
    Ok(())
}

#[laravel::test]
async fn date_pickers_write_calendar_dates(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let expires = field(&app.get("/admin/posts/create").acting_as(&author).await, "expires_on");
    assert_eq!(expires["component"], "DateTimePicker");
    assert_eq!(expires["withoutTime"], true);
    assert_eq!(expires["helperText"], "The last day the post is shown.");

    app.post("/admin/posts")
        .acting_as(&author)
        .json(json!({ "user_id": author.id, "title": "Expiring", "expires_on": "2026-12-31" }))
        .await
        .assert_redirect_to("/admin/posts");
    let post = Post::first_where(Post::title.eq("Expiring")).await?.expect("created");
    assert_eq!(post.expires_on, Some(civil::date(2026, 12, 31)));
    let edit = format!("/admin/posts/{}/edit", post.id);
    app.get(&edit)
        .acting_as(&author)
        .await
        .assert_inertia()
        .equals("record.expires_on", "2026-12-31");

    for invalid in ["2026-12-31T00:00:00Z", "31/12/2026", "2026-02-30"] {
        submit!(
            app.patch(format!("/admin/posts/{}", post.id)).acting_as(&author),
            &edit,
            json!({ "title": "Expiring", "expires_on": invalid })
        )
        .await
        .assert_redirect_back_with_errors(&["expires_on"]);
    }
    app.patch(format!("/admin/posts/{}", post.id))
        .acting_as(&author)
        .json(json!({ "title": "Expiring", "expires_on": null }))
        .await
        .assert_redirect_to("/admin/posts");
    assert_eq!(Post::find_or_fail(post.id).await?.expires_on, None);
    Ok(())
}

#[laravel::test]
async fn relationship_selects_search_the_related_records(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { name: "Zoe Admin", email: "zoe@example.com" }).await?;
    create!(User::factory() { name: "Ann Writer", email: "ann@example.com" }).await?;
    create!(User::factory() { name: "Bob Editor", email: "bob@example.com" }).await?;
    let guest = create!(User::factory() { name: "Gus Guest", email: "gus@guest.test" }).await?;

    let author = field(&app.get("/admin/posts/create").acting_as(&admin).await, "user_id");
    assert_eq!(author["relationship"], json!({ "titleAttribute": "name" }));
    assert!(author.get("options").is_none(), "the options come from the endpoint");

    let all = app.get("/admin/posts/fields/user_id/options").acting_as(&admin).await;
    all.assert_ok();
    let names: Vec<Value> = all
        .json()
        .as_array()
        .expect("a list of options")
        .iter()
        .map(|option| option["label"].clone())
        .collect();
    assert_eq!(
        names,
        ["Ann Writer", "Bob Editor", "Gus Guest", "Zoe Admin"],
        "ordered by title"
    );

    let found = app
        .get("/admin/posts/fields/user_id/options?search=edit")
        .acting_as(&admin)
        .await
        .json();
    let bob = User::first_where(User::email.eq("bob@example.com"))
        .await?
        .expect("bob");
    assert_eq!(found, json!([{ "value": bob.id.to_string(), "label": "Bob Editor" }]));
    let none = app
        .get("/admin/posts/fields/user_id/options?search=nobody")
        .acting_as(&admin)
        .await
        .json();
    assert_eq!(none, json!([]));

    // Only relationship selects have options, and only for users who may see the related records.
    for (url, status) in [
        ("/admin/posts/fields/title/options", 404),
        ("/admin/posts/fields/status/options", 404),
        ("/admin/nothing/fields/user_id/options", 404),
    ] {
        app.get(url).acting_as(&admin).await.assert_status(status);
    }
    app.get("/admin/posts/fields/user_id/options")
        .acting_as(&guest)
        .await
        .assert_forbidden();
    app.get("/admin/categories/fields/parent_id/options")
        .acting_as(&guest)
        .await
        .assert_ok();

    // The edit page names the chosen record before any search.
    let news = Category::create().name("News").slug("news").await?;
    let releases = Category::create()
        .name("Releases")
        .slug("releases")
        .parent_id(news.id)
        .await?;
    app.get("/admin/categories/releases/edit")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("optionLabels", json!({ "parent_id": "News" }));
    app.get("/admin/categories/news/edit")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("optionLabels", json!({}));
    let post = create!(Post::factory() { user: &admin }).await?;
    app.get(format!("/admin/posts/{}/edit", post.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("optionLabels", json!({}));
    let parents = app
        .get("/admin/categories/fields/parent_id/options?search=new")
        .acting_as(&admin)
        .await
        .json();
    assert_eq!(parents, json!([{ "value": news.id.to_string(), "label": "News" }]));
    assert_eq!(releases.parent_id, Some(news.id));
    Ok(())
}
