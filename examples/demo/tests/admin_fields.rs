use app::models::{Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;

#[laravel::test]
async fn text_inputs_hint_and_validate_their_variants(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.get("/admin/posts/create")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("resource.form.components.1.component", "TextInput")
        .equals("resource.form.components.1.name", "title")
        .equals("resource.form.components.1.required", true)
        .equals("resource.form.components.1.maxLength", 255)
        .missing("resource.form.components.1.type");
    app.get("/admin/users/create")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("resource.form.components.1.type", "email")
        .equals("resource.form.components.2.type", "password");

    let too_long = app
        .post("/admin/posts")
        .acting_as(&admin)
        .header("x-inertia", "true")
        .from("/admin/posts/create")
        .json(json!({ "user_id": admin.id.to_string(), "title": "x".repeat(256) }))
        .header("accept", "text/html, application/xhtml+xml")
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
    Ok(())
}

#[laravel::test]
async fn textarea_writes_a_nullable_text_column(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let page = app.get("/admin/posts/create").acting_as(&author).await;
    let body = page
        .assert_inertia()
        .prop("resource.form.components")
        .and_then(Value::as_array)
        .and_then(|components| components.iter().find(|component| component["name"] == "body"))
        .cloned()
        .expect("the form has a body field");
    assert_eq!(body["component"], "Textarea");
    assert_eq!(body["nullable"], true);
    assert_eq!(body["maxLength"], 5_000);
    assert_eq!(body["columnSpan"], "full");

    app.post("/admin/posts")
        .acting_as(&author)
        .json(json!({ "user_id": author.id, "title": "Lines", "body": "First line\nSecond line" }))
        .await
        .assert_redirect_to("/admin/posts");
    let post = Post::first_where(Post::title.eq("Lines"))
        .await?
        .expect("the post was created");
    assert_eq!(post.body.as_deref(), Some("First line\nSecond line"));

    app.post("/admin/posts")
        .acting_as(&author)
        .header("x-inertia", "true")
        .from("/admin/posts/create")
        .json(json!({ "user_id": author.id, "title": "Too long", "body": "x".repeat(5_001) }))
        // After `json`, which asks for JSON.
        .header("accept", "text/html, application/xhtml+xml")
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
async fn toggles_write_booleans_and_reject_anything_else(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    app.get("/admin/posts/create")
        .acting_as(&author)
        .await
        .assert_inertia()
        .equals("resource.form.components.3.component", "Toggle")
        .equals("resource.form.components.3.name", "published")
        .equals("resource.form.components.3.label", "Published")
        .equals("resource.form.components.3.required", false)
        .equals("resource.form.components.3.default", false);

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
        app.post("/admin/posts")
            .acting_as(&author)
            .header("x-inertia", "true")
            .from("/admin/posts/create")
            .json(json!({ "user_id": author.id, "title": "Not a boolean", "published": invalid }))
            .header("accept", "text/html, application/xhtml+xml")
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
    let components = create
        .assert_inertia()
        .prop("resource.form.components")
        .cloned()
        .expect("the form has components");
    let picker = components
        .as_array()
        .and_then(|components| components.iter().find(|component| component["name"] == "published_at"))
        .expect("the form has a published_at field");
    assert_eq!(picker["component"], "DateTimePicker");
    assert_eq!(picker["label"], "Published at");
    assert_eq!(picker["required"], false);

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
    app.patch(format!("/admin/posts/{}", post.id))
        .acting_as(&author)
        .header("x-inertia", "true")
        .from(&format!("/admin/posts/{}/edit", post.id))
        .json(json!({ "user_id": author.id, "title": "Scheduled", "published_at": "2026-12-02T10:30" }))
        .header("accept", "text/html, application/xhtml+xml")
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
