use app::models::{Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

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
