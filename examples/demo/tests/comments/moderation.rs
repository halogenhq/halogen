//! `Approve` and `MarkAsSpam`, one click per comment, and their bulk group: moderators, editors and
//! admins run them, and the others see why they can't.

use app::admin::actions::{Approve, ApproveSelected, MarkAsSpam, MarkSelectedAsSpam};
use app::admin::resources::CommentResource;
use app::models::{Comment, CommentStatus, Role};
use halogen::action::DeleteBulkAction;
use halogen::testing::prelude::*;
use halogen::{Color, Status};
use laravel::testing::prelude::*;

use crate::support::{draft, pending_comment, staff};

#[laravel::test]
async fn a_moderator_approves_or_marks_a_comment_in_one_click(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let kind = pending_comment(&post).await?;
    let rude = pending_comment(&post).await?;

    app.halogen()
        .index::<CommentResource>()
        .acting_as(&moderator)
        .await
        .assert_halogen()
        .equals(
            "resource.table.recordActions.0",
            json!({
                "name": "approve", "label": "Approve", "icon": "check", "color": "success",
                "view": "iconButton", "tooltip": "Show on the website", "requiresConfirmation": false,
                "keyBindings": ["a"],
            }),
        )
        .assert_action_has_label::<MarkAsSpam>("Mark as spam")
        .assert_action_has_color::<MarkAsSpam>(Color::Danger)
        .equals("resource.table.recordActions.1.view", "iconButton")
        .equals(
            "resource.table.recordActions.1.tooltip",
            "Hide from the website as spam",
        )
        .equals("resource.table.recordActions.2.group.0.name", "edit")
        .equals("resource.table.recordActions.2.group.1.name", "delete")
        .assert_record_action_visible::<Approve>(kind.id)
        .assert_record_action_visible::<MarkAsSpam>(kind.id);

    app.halogen()
        .call_action::<CommentResource, Approve>(kind.id, ())
        .acting_as(&moderator)
        .from("/admin/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Comment approved.");
    app.halogen()
        .call_action::<CommentResource, MarkAsSpam>(rude.id, ())
        .acting_as(&moderator)
        .from("/admin/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Comment marked as spam.");
    assert_eq!(Comment::find_or_fail(kind.id).await?.status, CommentStatus::Approved);
    assert_eq!(Comment::find_or_fail(rude.id).await?.status, CommentStatus::Spam);

    // Each tab offers the actions that move a comment out of it.
    app.halogen()
        .query([("tab", "approved")])
        .index::<CommentResource>()
        .acting_as(&moderator)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<Approve>(kind.id)
        .assert_record_action_visible::<MarkAsSpam>(kind.id);
    app.halogen()
        .query([("tab", "spam")])
        .index::<CommentResource>()
        .acting_as(&moderator)
        .await
        .assert_halogen()
        .assert_record_action_visible::<Approve>(rude.id)
        .assert_record_action_hidden::<MarkAsSpam>(rude.id);
    Ok(())
}

#[laravel::test]
async fn others_see_mark_as_spam_disabled_with_the_reason(app: Application) -> laravel::Result<()> {
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = pending_comment(&post).await?;

    for role in [Role::Viewer, Role::Author] {
        let member = staff(role).await?;
        app.halogen()
            .index::<CommentResource>()
            .acting_as(&member)
            .await
            .assert_halogen()
            .assert_record_action_hidden::<Approve>(comment.id)
            .assert_record_action_disabled::<MarkAsSpam>(
                comment.id,
                Some("Only moderators and editors moderate comments."),
            );
        app.halogen()
            .call_action::<CommentResource, MarkAsSpam>(comment.id, ())
            .acting_as(&member)
            .await
            .assert_forbidden();
    }
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Pending);
    Ok(())
}

#[laravel::test]
async fn the_bulk_group_moderates_the_selection(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comments = [
        pending_comment(&post).await?,
        pending_comment(&post).await?,
        pending_comment(&post).await?,
    ];
    let [first, second, third] = comments.map(|comment| comment.id);

    app.halogen()
        .index::<CommentResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .equals("resource.table.toolbarActions.0.group.0.name", "approve-selected")
        .equals("resource.table.toolbarActions.0.group.1.name", "mark-selected-as-spam")
        .equals("resource.table.toolbarActions.0.group.2.name", "delete")
        .assert_bulk_action_visible::<ApproveSelected>()
        .assert_bulk_action_visible::<MarkSelectedAsSpam>()
        .assert_bulk_action_visible::<DeleteBulkAction>();

    app.halogen()
        .call_bulk_action::<CommentResource, ApproveSelected>([first, second], ())
        .acting_as(&editor)
        .from("/admin/comments")
        .await
        .assert_redirect_back();
    app.halogen()
        .call_bulk_action::<CommentResource, MarkSelectedAsSpam>([second, third], ())
        .acting_as(&editor)
        .from("/admin/comments")
        .await
        .assert_redirect_back();
    let status = |id| async move { Ok::<_, laravel::Error>(Comment::find_or_fail(id).await?.status) };
    assert_eq!(status(first).await?, CommentStatus::Approved);
    assert_eq!(status(second).await?, CommentStatus::Spam);
    assert_eq!(status(third).await?, CommentStatus::Spam);

    app.halogen()
        .call_bulk_action::<CommentResource, DeleteBulkAction>([second, third], ())
        .acting_as(&editor)
        .from("/admin/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted 2.");
    app.assert_database_missing("comments", json!({ "status": "spam" }))
        .await;
    Ok(())
}
