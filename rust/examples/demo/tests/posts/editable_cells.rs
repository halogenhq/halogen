//! The posts list's editable cells: a writer corrects their post's reading time, and whoever may edit
//! a post closes its comments, each through the post form's field, under the policy's `update` and
//! the row's version. The pin, the section cell and the refusals are HTTP cases in
//! `conformance/http/editable-columns`.

use app::admin::resources::PostResource;
use app::models::{Post, Role, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{draft, forge, staff};

/// The post's version as its row in the list carries it, which a cell's write sends.
async fn row_version(app: &Application, user: &User, post: &Post) -> Value {
    let forge = forge().await.expect("The Forge");
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(user)
        .await
        .assert_halogen()
        .prop(&format!("recordVersions.{}", post.id))
        .cloned()
        .expect("the row's version")
}

#[laravel::test]
async fn a_writer_corrects_their_posts_reading_time_in_its_row(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let writer = staff(Role::Author).await?;
    let post = draft(&writer, "Rust 2027").await?;
    let colleagues = draft(&staff(Role::Author).await?, "Async traits").await?;

    let version = row_version(&app, &writer, &post).await;
    app.halogen()
        .tenant(&forge)
        .versions([(post.id, version)])
        .update_column::<PostResource, _>(post.id, Post::reading_time, 12)
        .acting_as_past_challenge(&writer)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Post saved");
    assert_eq!(Post::find_or_fail(post.id).await?.reading_time, Some(12));

    // The form's rules check the cell's value, and the cell shows their error.
    for minutes in [0, 601] {
        app.halogen()
            .tenant(&forge)
            .update_column::<PostResource, _>(post.id, Post::reading_time, minutes)
            .acting_as_past_challenge(&writer)
            .header("accept", "application/json")
            .await
            .assert_halogen_invalid([Post::reading_time]);
    }
    // A writer's list holds their own posts alone, so a colleague's isn't found.
    app.halogen()
        .tenant(&forge)
        .update_column::<PostResource, _>(colleagues.id, Post::reading_time, 12)
        .acting_as_past_challenge(&writer)
        .await
        .assert_not_found();
    app.halogen()
        .tenant(&forge)
        .update_column::<PostResource, _>(colleagues.id, Post::reading_time, 12)
        .acting_as_past_challenge(&staff(Role::Viewer).await?)
        .await
        .assert_forbidden();

    // A cleared input writes no reading time, which the edit page estimates again.
    app.halogen()
        .tenant(&forge)
        .update_column::<PostResource, _>(post.id, Post::reading_time, Value::Null)
        .acting_as_past_challenge(&writer)
        .from("/admin/forge/posts")
        .await
        .assert_redirect();
    assert_eq!(Post::find_or_fail(post.id).await?.reading_time, None);
    assert_eq!(
        Post::find_or_fail(colleagues.id).await?.reading_time,
        colleagues.reading_time
    );
    Ok(())
}

#[laravel::test]
async fn closing_comments_over_a_newer_save_writes_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let colleague = staff(Role::Editor).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let version = row_version(&app, &editor, &post).await;

    app.halogen()
        .tenant(&forge)
        .versions([(post.id, version.clone())])
        .update_column::<PostResource, _>(post.id, Post::comments_enabled, false)
        .acting_as_past_challenge(&colleague)
        .from("/admin/forge/posts")
        .await
        .assert_redirect();

    app.halogen()
        .tenant(&forge)
        .versions([(post.id, version)])
        .update_column::<PostResource, _>(post.id, Post::comments_enabled, true)
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The post has changed. Reload and try again.");
    assert!(!Post::find_or_fail(post.id).await?.comments_enabled);
    Ok(())
}
