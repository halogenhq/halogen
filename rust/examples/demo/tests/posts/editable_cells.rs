//! The posts list's editable cells: an editor pins a post to the home page from its row, a writer
//! corrects their post's reading time, and whoever may edit a post closes its comments, each through
//! the post form's field, under the policy's `update` and the row's version.

use app::admin::resources::PostResource;
use app::models::{Post, Role, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{ActingAsStaff, draft, forge, staff};

/// The post's version as its row in the list carries it, which a cell's write sends.
async fn row_version(app: &Application, user: &User, post: &Post) -> Value {
    let forge = forge().await.expect("The Forge");
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(user)
        .await
        .assert_halogen()
        .prop(&format!("recordVersions.{}", post.id))
        .cloned()
        .expect("the row's version")
}

#[laravel::test]
async fn an_editor_pins_a_post_to_the_home_page_from_its_row(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;
    let post = draft(&writer, "Rust 2027").await?;

    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .resource::<PostResource>()
        .assert_table_column_exists(Post::featured)
        .assert_table_column_exists(Post::comments_enabled)
        .assert_table_column_exists(Post::reading_time);

    let version = row_version(&app, &editor, &post).await;
    app.halogen()
        .tenant(&forge)
        .versions([(post.id, version)])
        .update_column::<PostResource, _>(post.id, Post::featured, true)
        .acting_as_staff(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Post saved");
    assert!(Post::find_or_fail(post.id).await?.featured);

    // The writer's table has no Featured column, as the form has no field for them.
    app.halogen()
        .tenant(&forge)
        .update_column::<PostResource, _>(post.id, Post::featured, false)
        .acting_as_staff(&writer)
        .await
        .assert_not_found();
    assert!(Post::find_or_fail(post.id).await?.featured);
    Ok(())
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
        .acting_as_staff(&writer)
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
            .acting_as_staff(&writer)
            .header("accept", "application/json")
            .await
            .assert_halogen_invalid(&["reading_time"]);
    }
    // A writer's list holds their own posts alone, so a colleague's isn't found.
    app.halogen()
        .tenant(&forge)
        .update_column::<PostResource, _>(colleagues.id, Post::reading_time, 12)
        .acting_as_staff(&writer)
        .await
        .assert_not_found();

    // A cleared input writes no reading time, which the edit page estimates again.
    app.halogen()
        .tenant(&forge)
        .update_column::<PostResource, _>(post.id, Post::reading_time, Value::Null)
        .acting_as_staff(&writer)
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
        .acting_as_staff(&colleague)
        .from("/admin/forge/posts")
        .await
        .assert_redirect();

    app.halogen()
        .tenant(&forge)
        .versions([(post.id, version)])
        .update_column::<PostResource, _>(post.id, Post::comments_enabled, true)
        .acting_as_staff(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The post changed since you opened it.");
    assert!(!Post::find_or_fail(post.id).await?.comments_enabled);
    Ok(())
}
