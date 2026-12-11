//! The "Undo" under the toast of `Approve` and of its bulk run, from the queue and from a post's
//! Comments page, which puts back each comment's status but those that changed since, once, for the
//! moderator who approved them, until the toast closes or ten minutes pass.

use app::admin::actions::{Approve, ApproveSelected, MarkAsSpam};
use app::admin::relation_managers::CommentsRelationManager;
use app::admin::resources::{CommentResource, PostResource};
use app::models::{Comment, CommentStatus, Role, User};
use halogen::events::RecordUpdated;
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::event;
use laravel::testing::prelude::*;

use crate::support::ActingAsStaff;
use crate::support::{draft, forge, pending_comment, staff};

/// Approves `comments` from the queue's selection as `moderator`, and returns the URL of the undo
/// that the run's toast offers.
async fn approve_selected(app: &Application, moderator: &User, comments: &[i64]) -> String {
    let forge = forge().await.expect("The Forge");
    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<CommentResource, ApproveSelected>(comments.iter().copied(), ())
        .acting_as_staff(moderator)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, &format!("Approve: done for {}.", comments.len()))
        .undo_url()
}

#[laravel::test]
async fn a_moderator_undoes_a_bulk_approve_but_for_a_comment_changed_since(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let colleague = staff(Role::Editor).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let mut comments = Vec::new();
    for _ in 0..10 {
        comments.push(pending_comment(&post).await?.id);
    }
    let undo = approve_selected(&app, &moderator, &comments).await;

    // A colleague hides one of them as spam before the moderator undoes the approval.
    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, MarkAsSpam>(comments[0], ())
        .acting_as_staff(&colleague)
        .await
        .assert_redirect();

    let events = event::fake();
    app.halogen::<User>()
        .undo(&undo)
        .acting_as_staff(&moderator)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notification(
            Notification::new("Undone.")
                .status(Status::Warning)
                .body("1 comment changed since and was kept."),
        );
    assert_eq!(Comment::find_or_fail(comments[0]).await?.status, CommentStatus::Spam);
    for id in &comments[1..] {
        assert_eq!(Comment::find_or_fail(*id).await?.status, CommentStatus::Pending);
    }
    events.assert_dispatched_times::<RecordUpdated>(9);
    events.assert_dispatched_where::<RecordUpdated>(|event| {
        event
            .change("status")
            .is_some_and(|change| change.old == "approved" && change.new == "pending")
    });
    Ok(())
}

#[laravel::test]
async fn an_approval_from_a_comments_row_is_undone_from_its_toast(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = pending_comment(&post).await?;

    let undo = app
        .halogen()
        .tenant(&forge)
        .call_action::<CommentResource, Approve>(comment.id, ())
        .acting_as_staff(&moderator)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Comment approved.")
        .undo_url();
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Approved);

    app.halogen::<User>()
        .undo(&undo)
        .acting_as_staff(&moderator)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notification(Notification::new("Undone.").status(Status::Success));
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Pending);
    Ok(())
}

#[laravel::test]
async fn an_approval_from_a_posts_comments_page_is_undone_from_its_toast(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let colleague = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = pending_comment(&post).await?;
    let comments = app
        .halogen()
        .tenant(&forge)
        .relation_manager::<PostResource, CommentsRelationManager>(post.id);
    let from = comments.page_url();

    let undo = comments
        .call_action::<Approve>(comment.id, ())
        .acting_as_staff(&moderator)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Comment approved.")
        .undo_url();
    // The undo is the comments' own, as the queue's is.
    assert!(undo.contains("/comments/undo/"), "{undo}");
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Approved);

    app.halogen::<User>()
        .undo(&undo)
        .acting_as_staff(&colleague)
        .await
        .assert_not_found();
    app.halogen::<User>()
        .undo(&undo)
        .acting_as_staff(&moderator)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notification(Notification::new("Undone.").status(Status::Success));
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Pending);
    Ok(())
}

#[laravel::test]
async fn an_undo_works_once_for_whom_ran_it_until_its_toast_closes_or_it_expires(
    app: Application,
) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let colleague = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let first = pending_comment(&post).await?.id;
    let second = pending_comment(&post).await?.id;
    let third = pending_comment(&post).await?.id;
    let undo = approve_selected(&app, &moderator, &[first]).await;

    app.halogen::<User>()
        .undo(&undo)
        .acting_as_staff(&colleague)
        .await
        .assert_not_found();
    app.halogen::<User>()
        .undo(&undo.replace("/comments/", "/posts/"))
        .acting_as_staff(&moderator)
        .await
        .assert_not_found();
    app.halogen::<User>()
        .undo(&undo)
        .acting_as_staff(&moderator)
        .await
        .assert_redirect();
    app.halogen::<User>()
        .undo(&undo)
        .acting_as_staff(&moderator)
        .await
        .assert_not_found();
    assert_eq!(Comment::find_or_fail(first).await?.status, CommentStatus::Pending);

    // A toast that closes without its Undo forgets it.
    let closed = approve_selected(&app, &moderator, &[third]).await;
    app.halogen::<User>()
        .forget_undo(&closed)
        .acting_as_staff(&colleague)
        .await
        .assert_not_found();
    app.halogen::<User>()
        .forget_undo(&closed)
        .acting_as_staff(&moderator)
        .await
        .assert_status(204);
    app.halogen::<User>()
        .undo(&closed)
        .acting_as_staff(&moderator)
        .await
        .assert_not_found();
    assert_eq!(Comment::find_or_fail(third).await?.status, CommentStatus::Approved);

    let expired = approve_selected(&app, &moderator, &[second]).await;
    app.travel(11.minutes());
    app.halogen::<User>()
        .undo(&expired)
        .acting_as_staff(&moderator)
        .await
        .assert_not_found();
    assert_eq!(Comment::find_or_fail(second).await?.status, CommentStatus::Approved);
    Ok(())
}
