use app::admin::{PostResource, UserResource};
use app::models::{Post, User};
use laravel::event;
use laravel::model::{Created, Updated};
use laravel::testing::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

const POST_FIELDS: &[&str] = &["title", "body", "published", "published_at"];

fn input(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => unreachable!("input is a JSON object"),
    }
}

async fn post(title: &str) -> laravel::Result<Post> {
    PostResource::store(input(json!({ "title": title, "body": "Body" })), POST_FIELDS).await
}

#[laravel::test]
async fn store_runs_the_creating_hook_and_dispatches_created(app: Application) -> laravel::Result<()> {
    let events = event::fake();

    let post = PostResource::store(
        input(json!({
            "title": "Hello World",
            "body": "First",
            "published": true,
            "published_at": "2026-12-02T10:00:00Z",
        })),
        POST_FIELDS,
    )
    .await?;

    assert_eq!(post.slug, "hello-world");
    assert!(post.published);
    assert!(post.published_at.is_some());
    events.assert_dispatched_where::<Created<Post>>(|event| event.model.id == post.id);
    app.assert_database_has(
        "posts",
        json!({ "id": post.id, "slug": "hello-world", "body": "First" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn update_runs_the_updating_hook_and_dispatches_updated(_app: Application) -> laravel::Result<()> {
    let mut post = post("Old Title").await?;
    let events = event::fake();

    PostResource::update(&mut post, input(json!({ "title": "New Title" })), POST_FIELDS).await?;

    assert_eq!(post.slug, "new-title");
    assert_eq!(post.body.as_deref(), Some("Body"));
    events.assert_dispatched_where::<Updated<Post>>(|event| event.changes.has(Post::title));
    let fresh = Post::find_or_fail(post.id).await?;
    assert_eq!((fresh.title.as_str(), fresh.slug.as_str()), ("New Title", "new-title"));

    Ok(())
}

#[laravel::test]
async fn a_missing_field_is_untouched_and_null_clears_a_nullable_column(_app: Application) -> laravel::Result<()> {
    let mut post = post("Keep").await?;

    PostResource::update(&mut post, input(json!({ "body": null })), POST_FIELDS).await?;

    let fresh = Post::find_or_fail(post.id).await?;
    assert_eq!(fresh.title, "Keep");
    assert_eq!(fresh.body, None);

    Ok(())
}

#[laravel::test]
async fn a_value_of_the_wrong_type_is_a_field_error_and_writes_nothing(app: Application) {
    let events = event::fake();

    let error = PostResource::store(
        input(json!({ "title": null, "published": "yes", "body": "Body" })),
        POST_FIELDS,
    )
    .await
    .unwrap_err();

    let errors = serde_json::to_value(error.downcast_ref::<InvalidInput>().expect("field errors")).unwrap();
    assert_eq!(
        errors,
        json!({
            "title": ["The title field is invalid."],
            "published": ["The published field is invalid."],
        })
    );
    events.assert_nothing_dispatched();
    app.assert_database_empty("posts").await;
}

#[laravel::test]
async fn only_writable_form_fields_are_written(_app: Application) -> laravel::Result<()> {
    let post = PostResource::store(
        input(json!({ "id": 999_999, "title": "Safe", "slug": "evil", "published": true })),
        &["title"],
    )
    .await?;

    assert_ne!(post.id, 999_999);
    assert_eq!(post.slug, "safe");
    assert!(!post.published, "`published` isn't writable in this form");

    Ok(())
}

#[laravel::test]
async fn a_password_is_hashed_through_the_typed_setter(_app: Application) -> laravel::Result<()> {
    let user = UserResource::store(
        input(json!({ "name": "Ann", "email": "ann@example.com", "password": "secret-password" })),
        &["name", "email", "password"],
    )
    .await?;

    let stored = User::find_or_fail(user.id).await?;
    assert_ne!(stored.password.as_ref(), "secret-password");
    assert!(laravel::hash::check("secret-password", &stored.password).await);

    Ok(())
}

/// The gap in limitation 9: a missing non-nullable column without a default reaches the INSERT,
/// which fails with a database error rather than a field error. The Rules layer must require it.
#[laravel::test]
async fn a_missing_required_column_fails_at_the_insert_not_as_a_field_error(app: Application) {
    let error = PostResource::store(input(json!({ "body": "No title" })), POST_FIELDS)
        .await
        .unwrap_err();

    assert!(error.downcast_ref::<InvalidInput>().is_none());
    assert_eq!(error.status(), 500);
    app.assert_database_empty("posts").await;
}

/// Option 2 for comparison: a query's typed `update()` is public but skips hooks and events.
#[laravel::test]
async fn a_query_update_skips_hooks_and_events(_app: Application) -> laravel::Result<()> {
    let post = post("Before").await?;
    let events = event::fake();

    Post::query()
        .filter(Post::id.eq(post.id))
        .update()
        .title("After")
        .await?;

    let fresh = Post::find_or_fail(post.id).await?;
    assert_eq!((fresh.title.as_str(), fresh.slug.as_str()), ("After", "before"));
    events.assert_nothing_dispatched();

    Ok(())
}
