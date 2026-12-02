//! Action rate limits (P8): "Change author" runs five times a minute on each post, and "Publish
//! selected" ten times a minute, through the framework's rate limiter. A run over the limit is a
//! `429` whose page carries the toast that tells when to try again.

use app::admin::actions::{ChangeAuthor, ChangeAuthorInput, PublishSelected};
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::rate_limit::TooManyAttempts;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};

/// The request as the panel's page sends it: an Inertia visit from the list.
fn visit(request: TestRequest, user: &User, version: &str) -> TestRequest {
    request
        .acting_as(user)
        .from("/admin/posts")
        .header("x-inertia", "true")
        .header("x-inertia-version", version)
        .header("accept", "text/html, application/xhtml+xml")
}

/// The panel's asset version, which an Inertia visit sends.
async fn version(app: &Application, user: &User) -> String {
    let page = app.get("/admin").acting_as(user).await;
    page.assert_inertia().page().version.clone()
}

#[track_caller]
fn assert_throttled(response: &TestResponse) {
    response
        .assert_status(429)
        .assert_header_present("retry-after")
        .assert_error::<TooManyAttempts>();
    let page = response.assert_halogen();
    let toast = &page.page().flash["toast"];
    assert_eq!(toast["status"], "danger");
    assert_eq!(toast["title"], "Too many attempts");
    assert!(
        toast["body"]
            .as_str()
            .is_some_and(|body| body.starts_with("Please try again in ")),
        "{toast}"
    );
}

#[laravel::test]
async fn a_record_action_over_its_rate_limit_is_a_429_with_a_toast(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann }).await?;
    let other = create!(Post::factory() { user: &ann }).await?;
    let version = version(&app, &ann).await;
    let change_author = |post: &Post, author: &User| {
        let input = ChangeAuthorInput { user_id: author.id };
        visit(
            app.halogen().call_action::<PostResource, ChangeAuthor>(post.id, input),
            &ann,
            &version,
        )
    };

    for _ in 0..5 {
        change_author(&post, &ann).await.assert_redirect();
    }
    assert_throttled(&change_author(&post, &bob).await);
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, ann.id);

    // The limit counts each post on its own, and gives the runs back over the minute.
    change_author(&other, &bob).await.assert_redirect();
    app.travel(1.minutes());
    change_author(&post, &bob).await.assert_redirect();
    assert_eq!(Post::find_or_fail(post.id).await?.user_id, bob.id);
    Ok(())
}

#[laravel::test]
async fn a_bulk_action_over_its_rate_limit_is_a_429_with_a_toast(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let draft = create!(Post::factory() { user: &ann, published: false }).await?;
    let version = version(&app, &ann).await;
    let publish = || {
        visit(
            app.halogen()
                .call_bulk_action::<PostResource, PublishSelected>([draft.id], ()),
            &ann,
            &version,
        )
    };

    for _ in 0..10 {
        publish().await.assert_redirect();
    }
    assert_throttled(&publish().await);
    Ok(())
}
