//! `SubmitForReview` (T16.9), one action of both panels: in `/admin`, a writer sends their draft to the editors from
//! its row on Posts, and its rule turns away a post that the editors already have.

use app::admin::actions::SubmitForReview;
use app::admin::resources::PostResource;
use app::models::{Post, Role, Stage};
use app::write::Write;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{ActingAsStaff, draft, staff};

#[laravel::test]
async fn a_writer_sends_their_draft_to_the_editors_from_its_row(app: Application) -> laravel::Result<()> {
    let writer = staff(Role::Contributor).await?;
    let post = draft(&writer, "Rust on the ESP32").await?;
    let in_review = create!(Post::factory().stage(Stage::InReview) { user: &writer, title: "Embassy" }).await?;

    app.halogen()
        .index::<PostResource>()
        .acting_as_staff(&writer)
        .await
        .assert_halogen()
        .assert_record_action_visible::<SubmitForReview>(post.id)
        .assert_record_action_hidden::<SubmitForReview>(in_review.id);

    app.halogen()
        .call_action::<PostResource, SubmitForReview>(post.id, ())
        .acting_as_staff(&writer)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("toasts.0.title", "Sent for review.")
        .flash("toasts.0.body", "Rust on the ESP32")
        .flash("toasts.0.status", "success");
    assert_eq!(Post::find_or_fail(post.id).await?.stage, Stage::InReview);
    Ok(())
}

#[laravel::test]
async fn a_post_already_in_review_or_another_writers_stays_where_it_is(app: Application) -> laravel::Result<()> {
    let writer = staff(Role::Author).await?;
    let colleague = staff(Role::Author).await?;
    let in_review = create!(Post::factory().stage(Stage::InReview) { user: &writer }).await?;
    let theirs = draft(&colleague, "Their draft").await?;

    app.halogen()
        .call_action::<PostResource, SubmitForReview>(in_review.id, ())
        .acting_as_staff(&writer)
        .await
        .assert_forbidden();
    // A writer reaches no colleague's post at all.
    app.halogen()
        .call_action::<PostResource, SubmitForReview>(theirs.id, ())
        .acting_as_staff(&writer)
        .await
        .assert_not_found();
    assert_eq!(Post::find_or_fail(theirs.id).await?.stage, Stage::Draft);
    Ok(())
}

#[laravel::test]
async fn a_panel_without_the_posts_runs_none_of_their_actions(app: Application) -> laravel::Result<()> {
    let writer = staff(Role::Contributor).await?;
    let post = draft(&writer, "Rust on the ESP32").await?;

    app.halogen()
        .panel::<Write>()
        .call_action::<PostResource, SubmitForReview>(post.id, ())
        .acting_as(&writer)
        .await
        .assert_not_found();
    assert_eq!(Post::find_or_fail(post.id).await?.stage, Stage::Draft);
    Ok(())
}
