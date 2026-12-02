use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn the_post_form_shows_published_at_only_while_published(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    assert_eq!(
        create.form_field("published_at")["visibleWhen"],
        json!({ "op": "isTrue", "field": "published" })
    );
    assert!(create.form_field("published").get("visibleWhen").is_none());
    Ok(())
}

#[laravel::test]
async fn a_create_ignores_and_drops_a_hidden_field(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let store = |published: bool, published_at: &str| {
        app.halogen()
            .store::<PostResource>(json!({
                "user_id": author.id,
                "title": if published { "Live" } else { "Draft" },
                "published": published,
                "published_at": published_at,
            }))
            .acting_as(&author)
    };

    store(false, "not a timestamp").await.assert_redirect_to("/admin/posts");
    let draft = Post::first_where(Post::title.eq("Draft"))
        .await?
        .expect("the draft was created");
    assert!(!draft.published);
    assert_eq!(draft.published_at, None, "a hidden field isn't written");

    store(true, "not a timestamp")
        .await
        .assert_unprocessable()
        .assert_invalid(&["published_at"]);
    store(true, "2026-12-02T10:00:00Z")
        .await
        .assert_redirect_to("/admin/posts");
    let live = Post::first_where(Post::title.eq("Live"))
        .await?
        .expect("the post was created");
    let at: Timestamp = "2026-12-02T10:00:00Z".parse().expect("a valid timestamp");
    assert_eq!(live.published_at, Some(at));
    Ok(())
}

#[laravel::test]
async fn an_update_keeps_the_value_of_a_hidden_field(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = create!(Post::factory().published() { user: &author }).await?;
    let at = Post::find_or_fail(post.id).await?.published_at;
    assert!(at.is_some(), "a published post has a date");

    app.halogen()
        .update::<PostResource>(
            post.id,
            json!({ "title": "Unpublished", "published": false, "published_at": null }),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to("/admin/posts");
    let unpublished = Post::find_or_fail(post.id).await?;
    assert!(!unpublished.published);
    assert_eq!(
        unpublished.published_at, at,
        "the hidden field submits nothing, so the record keeps its value"
    );

    app.halogen()
        .update::<PostResource>(
            post.id,
            json!({ "title": "Unpublished", "published": false, "published_at": "tomorrow" }),
        )
        .acting_as(&author)
        .submitted_from(&app.halogen().edit_url::<PostResource>(post.id))
        .await
        .assert_redirect_to("/admin/posts");

    app.halogen()
        .update::<PostResource>(
            post.id,
            json!({ "title": "Republished", "published": true, "published_at": null }),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to("/admin/posts");
    let republished = Post::find_or_fail(post.id).await?;
    assert!(republished.published);
    assert_eq!(republished.published_at, None, "a shown field writes its value");
    Ok(())
}
