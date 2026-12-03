//! Tabs and the Wizard (P29). The User form keeps its recovery code in a tab of its own, and a
//! comment is written in two steps, each validated on the server over the Precognition protocol on
//! the resource's own `store` and `update` routes (D29) before the next step opens. A relation
//! manager's modal validates its steps on the manager's routes in the same way.

use app::admin::relation_managers::PostsRelationManager;
use app::admin::resources::{CommentResource, MeetupResource, UserResource};
use app::models::{Comment, Meetup, Post, User};
use halogen::events::{RecordCreated, RecordUpdated};
use halogen::testing::prelude::*;
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::json;

/// A wizard step's request: a Precognition request that validates only `fields`.
fn step(request: TestRequest, user: &User, fields: &str) -> TestRequest {
    request
        .acting_as(user)
        .header("accept", "application/json")
        .header("precognition", "true")
        .header("precognition-validate-only", fields)
}

#[track_caller]
fn assert_valid(response: &TestResponse) {
    response
        .assert_no_content()
        .assert_header("precognition", "true")
        .assert_header("precognition-success", "true");
}

#[track_caller]
fn assert_invalid(response: &TestResponse, fields: &[&str]) {
    response
        .assert_status(422)
        .assert_header("precognition", "true")
        .assert_header_missing("precognition-success");
    let errors = response.json()["errors"].clone();
    let mut names: Vec<&str> = errors
        .as_object()
        .expect("the errors")
        .keys()
        .map(String::as_str)
        .collect();
    names.sort_unstable();
    assert_eq!(names, fields, "{errors}");
}

#[laravel::test]
async fn the_user_form_lays_out_its_fields_in_tabs(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let page = app
        .halogen()
        .create::<UserResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    page.equals("resource.form.components.0.component", "Tabs")
        .equals("resource.form.components.0.children.0.component", "Tab")
        .equals("resource.form.components.0.children.0.key", "profile")
        .equals("resource.form.components.0.children.0.icon", "user")
        .equals("resource.form.components.0.children.1.key", "recovery")
        .assert_form_field_exists("recovery_code");

    // A field in a tab is validated and written as any other.
    let tess = create!(User::factory() { name: "Tess" }).await?;
    app.halogen()
        .update::<UserResource>(
            tess.id,
            FormData::new()
                .set(User::name, "Tess")
                .set(User::email, &tess.email)
                .set(User::recovery_code, "x".repeat(65)),
        )
        .acting_as(&admin)
        .submitted_from(&app.halogen().edit_url::<UserResource>(tess.id))
        .await
        .assert_redirect_back_with_errors(&["recovery_code"]);
    Ok(())
}

#[laravel::test]
async fn a_wizard_step_is_validated_alone_and_writes_nothing(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let post = create!(Post::factory() { user: &admin, title: "Hello" }).await?;
    let store = |input: FormData<Comment>| app.halogen().store::<CommentResource>(input);
    let comment = |body: &str| FormData::new().set(Comment::post_id, post.id).set(Comment::body, body);

    let response = step(store(FormData::new().set(Comment::body, "")), &admin, "post_id").await;
    assert_invalid(&response, &["post_id"]);
    assert_eq!(
        response.json()["errors"]["post_id"],
        json!(["The post field is required."])
    );

    // The body, which a later step asks for, isn't validated yet.
    assert_valid(&step(store(comment("")), &admin, "post_id").await);
    let response = step(store(comment("")), &admin, "post_id,body").await;
    assert_invalid(&response, &["body"]);
    assert_valid(&step(store(comment("Nice")), &admin, "post_id,body").await);
    assert_eq!(
        Comment::query().count().await?,
        0,
        "a Precognition request writes nothing"
    );

    // The last step submits as any save.
    store(comment("Nice"))
        .acting_as(&admin)
        .submitted_from(&app.halogen().create_url::<CommentResource>())
        .await
        .assert_redirect();
    assert_eq!(Comment::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn a_wizard_step_checks_its_relationship_against_the_users_scope(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let author = create!(User::factory() { email: "ann@author.test" }).await?;
    let theirs = create!(Post::factory() { user: &editor, title: "Theirs" }).await?;
    let own = create!(Post::factory() { user: &author, title: "Own" }).await?;
    let store = |post: i64| {
        app.halogen()
            .store::<CommentResource>(FormData::new().set(Comment::post_id, post).set(Comment::body, ""))
    };

    assert_invalid(&step(store(theirs.id), &author, "post_id").await, &["post_id"]);
    assert_valid(&step(store(own.id), &author, "post_id").await);
    Ok(())
}

#[laravel::test]
async fn a_wizard_step_is_authorized_first(app: Application) -> laravel::Result<()> {
    let reader = create!(User::factory() { email: "reed@readonly.test" }).await?;
    let response = step(
        app.halogen().store::<CommentResource>(FormData::new()),
        &reader,
        "post_id",
    )
    .await;
    response
        .assert_status(403)
        .assert_header("precognition", "true")
        .assert_json_path("message", "You can't write comments.");
    assert_eq!(Comment::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn an_edits_step_validates_without_saving_or_conflicting(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let post = create!(Post::factory() { user: &admin, title: "Hello" }).await?;
    let comment = Comment::create().post_id(post.id).body("Before").await?;
    let update = |body: &str| {
        app.halogen().update::<CommentResource>(
            comment.id,
            FormData::new().set(Comment::body, body).version(json!("stale")),
        )
    };

    let response = step(update(""), &admin, "body").await;
    assert_invalid(&response, &["body"]);
    assert_valid(&step(update("After"), &admin, "body").await);
    assert_eq!(Comment::find_or_fail(comment.id).await?.body, "Before");
    Ok(())
}

#[laravel::test]
async fn wizard_steps_are_throttled(app: Application) -> laravel::Result<()> {
    // The limit refills one step a second, so a slow run would earn the 61st back.
    app.freeze_time();
    let admin = User::factory().create().await?;
    let store = || app.halogen().store::<CommentResource>(FormData::new());
    for _ in 0..60 {
        step(store(), &admin, "post_id").await.assert_status(422);
    }
    step(store(), &admin, "post_id")
        .await
        .assert_status(429)
        .assert_header("precognition", "true")
        .assert_header_present("retry-after");
    // A save isn't a step, so it isn't throttled with them.
    store()
        .acting_as(&admin)
        .submitted_from(&app.halogen().create_url::<CommentResource>())
        .await
        .assert_redirect_back_with_errors(&["post_id", "body"]);
    Ok(())
}

#[laravel::test]
async fn a_step_reports_a_value_that_its_column_cant_take(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let store = |starts_at: &str| {
        app.halogen()
            .store_raw::<MeetupResource>(json!({ "starts_at": starts_at }))
    };

    // "25:99" fills the required field, but no time of day decodes from it, as the save would find.
    assert_invalid(&step(store("25:99"), &admin, "starts_at").await, &["starts_at"]);
    assert_valid(&step(store("18:30"), &admin, "starts_at").await);
    assert_eq!(Meetup::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_relation_managers_steps_validate_without_writing(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let post = create!(Post::factory() { user: &owner, title: "Before" }).await?;
    let posts = app
        .halogen::<User>()
        .relation_manager::<UserResource, PostsRelationManager>(owner.id);
    let events = event::fake();

    // The create modal's steps, on the manager's `store` route.
    assert_invalid(
        &step(posts.store(FormData::new().set(Post::title, "")), &owner, "title").await,
        &["title"],
    );
    assert_valid(&step(posts.store(FormData::new().set(Post::title, "Draft")), &owner, "title").await);

    // The edit modal's steps, on its `update` route, where an older version is no conflict yet.
    let update = |title: &str| posts.update(post.id, FormData::new().set(Post::title, title).version(json!("stale")));
    assert_invalid(&step(update(""), &owner, "title").await, &["title"]);
    assert_valid(&step(update("After"), &owner, "title").await);

    assert_eq!(Post::query().count().await?, 1, "a step creates nothing");
    assert_eq!(Post::find_or_fail(post.id).await?.title, "Before", "nor saves");
    events
        .assert_not_dispatched::<RecordCreated>()
        .assert_not_dispatched::<RecordUpdated>();
    Ok(())
}
