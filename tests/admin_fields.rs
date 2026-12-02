use app::models::{Post, User};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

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
