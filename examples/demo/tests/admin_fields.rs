use app::models::{Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;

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
