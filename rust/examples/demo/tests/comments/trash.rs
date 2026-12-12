//! The comments' trash: a moderator's delete puts a comment there, out of the queue, the website,
//! its post's comment count and View page, the Deleted records filter lists it, an editor restores
//! it, from the delete's own toast too, on the comments' list and on a post's Comments page, and an
//! admin deletes it for good.

use app::admin::relation_managers::CommentsRelationManager;
use app::admin::resources::{CommentResource, PostResource};
use app::models::{Comment, Role, User};
use halogen::action::{DeleteAction, DeleteBulkAction, ForceDeleteAction, RestoreAction, RestoreBulkAction};
use halogen::events::{RecordDeleted, RecordUpdated};
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::event;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::ActingAsStaff;
use crate::support::{draft, forge, pending_comment, staff};

/// Puts `comment` in the trash as a moderator does from its row.
async fn trash(app: &Application, comment: i64) -> laravel::Result<()> {
    let forge = forge().await?;
    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, DeleteAction>(comment, ())
        .acting_as_staff(&staff(Role::Moderator).await?)
        .from("/admin/forge/comments")
        .await
        .assert_redirect();
    Ok(())
}

#[laravel::test]
async fn a_moderators_delete_puts_the_comment_in_the_trash_out_of_the_queue(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let deleted = pending_comment(&post).await?;
    let kept = pending_comment(&post).await?;

    let events = event::fake();
    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, DeleteAction>(deleted.id, ())
        .acting_as_staff(&moderator)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted.")
        // A moderator restores nothing, so the toast offers no Restore.
        .assert_no_toast_action("restore");
    events.assert_dispatched_times::<RecordDeleted>(1);
    assert!(Comment::find_or_fail(deleted.id).await?.deleted_at.is_some());

    let list = |trashed: Option<&'static str>| {
        let query: Vec<(&str, &str)> = trashed.map(|value| ("filter[trashed]", value)).into_iter().collect();
        app.halogen()
            .tenant(&forge)
            .query(query)
            .index::<CommentResource>()
            .acting_as_staff(&moderator)
    };
    list(None)
        .await
        .assert_halogen()
        .assert_table_filter_exists("trashed")
        .assert_can_see_table_records([kept.id])
        .assert_can_not_see_table_records([deleted.id])
        .assert_record_action_visible::<DeleteAction>(kept.id)
        .assert_record_action_hidden::<RestoreAction>(kept.id)
        .assert_record_action_hidden::<ForceDeleteAction>(kept.id);
    list(Some("1"))
        .await
        .assert_halogen()
        .assert_can_see_table_records([kept.id, deleted.id]);
    list(Some("0"))
        .await
        .assert_halogen()
        .assert_can_see_table_records([deleted.id])
        .assert_can_not_see_table_records([kept.id])
        .assert_record_action_hidden::<DeleteAction>(deleted.id)
        .assert_record_action_hidden::<RestoreAction>(deleted.id)
        .assert_record_action_hidden::<ForceDeleteAction>(deleted.id);

    // A comment in the trash is deleted once.
    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, DeleteAction>(deleted.id, ())
        .acting_as_staff(&moderator)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn editors_restore_and_admins_delete_for_good(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (moderator, editor, admin) = (
        staff(Role::Moderator).await?,
        staff(Role::Editor).await?,
        staff(Role::Admin).await?,
    );
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = pending_comment(&post).await?;
    let unwanted = pending_comment(&post).await?;
    trash(&app, comment.id).await?;
    trash(&app, unwanted.id).await?;

    let trashed = |user| {
        app.halogen()
            .tenant(&forge)
            .query([("filter[trashed]", "0")])
            .index::<CommentResource>()
            .acting_as_staff(user)
    };
    trashed(&editor)
        .await
        .assert_halogen()
        .assert_record_action_visible::<RestoreAction>(comment.id)
        .assert_record_action_hidden::<ForceDeleteAction>(comment.id);
    trashed(&admin)
        .await
        .assert_halogen()
        .assert_record_action_visible::<RestoreAction>(comment.id)
        .assert_record_action_visible::<ForceDeleteAction>(comment.id);

    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, RestoreAction>(comment.id, ())
        .acting_as_staff(&moderator)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, ForceDeleteAction>(comment.id, ())
        .acting_as_staff(&editor)
        .await
        .assert_forbidden();

    let events = event::fake();
    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, RestoreAction>(comment.id, ())
        .acting_as_staff(&editor)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Restored.");
    events.assert_dispatched_times::<RecordUpdated>(1);
    assert_eq!(Comment::find_or_fail(comment.id).await?.deleted_at, None);
    // Only a comment in the trash is restored or deleted for good.
    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, RestoreAction>(comment.id, ())
        .acting_as_staff(&editor)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, ForceDeleteAction>(comment.id, ())
        .acting_as_staff(&admin)
        .await
        .assert_forbidden();

    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, ForceDeleteAction>(unwanted.id, ())
        .acting_as_staff(&admin)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted permanently.");
    events.assert_dispatched_times::<RecordDeleted>(1);
    assert!(Comment::find(unwanted.id).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn an_editors_delete_is_restored_from_its_toast(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = pending_comment(&post).await?;

    let restore = app
        .halogen()
        .tenant(&forge)
        .call_action::<CommentResource, DeleteAction>(comment.id, ())
        .acting_as_staff(&editor)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted.")
        .toast_action_url("restore");
    assert_eq!(
        restore,
        format!("http://localhost/admin/forge/comments/{}/actions/restore", comment.id)
    );
    assert!(Comment::find_or_fail(comment.id).await?.deleted_at.is_some());

    app.post(&restore)
        .acting_as_staff(&editor)
        .json(json!({}))
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Restored.");
    assert_eq!(Comment::find_or_fail(comment.id).await?.deleted_at, None);
    Ok(())
}

#[laravel::test]
async fn a_bulk_delete_is_restored_from_its_toast_for_whom_may_restore(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (moderator, editor) = (staff(Role::Moderator).await?, staff(Role::Editor).await?);
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let [first, second, third] = [
        pending_comment(&post).await?.id,
        pending_comment(&post).await?.id,
        pending_comment(&post).await?.id,
    ];

    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<CommentResource, DeleteBulkAction>([first], ())
        .acting_as_staff(&moderator)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted 1.")
        .assert_no_toast_action("undo");

    let undo = app
        .halogen()
        .tenant(&forge)
        .call_bulk_action::<CommentResource, DeleteBulkAction>([second, third], ())
        .acting_as_staff(&editor)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted 2.")
        .undo_url();
    app.post(&undo).acting_as_staff(&moderator).await.assert_not_found();
    app.post(&undo)
        .acting_as_staff(&editor)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notification(Notification::new("Undone.").status(Status::Success));
    for id in [second, third] {
        assert_eq!(Comment::find_or_fail(id).await?.deleted_at, None);
    }
    assert!(Comment::find_or_fail(first).await?.deleted_at.is_some());

    // The selection's Restore takes the trash's comments out of it, and refuses the others.
    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<CommentResource, RestoreBulkAction>([first, second], ())
        .acting_as_staff(&editor)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Restore: done for 1, skipped 1.");
    assert_eq!(Comment::find_or_fail(first).await?.deleted_at, None);
    Ok(())
}

#[laravel::test]
async fn a_posts_comments_page_deletes_into_the_trash_and_leaves_it_out(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (moderator, editor) = (staff(Role::Moderator).await?, staff(Role::Editor).await?);
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = pending_comment(&post).await?;
    let gone = pending_comment(&post).await?;
    let slip = pending_comment(&post).await?;
    let comments = app
        .halogen()
        .tenant(&forge)
        .relation_manager::<PostResource, CommentsRelationManager>(post.id);
    let from = comments.page_url();

    comments
        .call_action::<DeleteAction>(gone.id, ())
        .acting_as_staff(&moderator)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted.")
        // A moderator restores nothing, so the toast offers no Restore.
        .assert_no_toast_action("undo");
    assert!(Comment::find_or_fail(gone.id).await?.deleted_at.is_some());

    // An editor's delete offers the Restore that the comments' own list offers, under their slug.
    let restore = comments
        .call_action::<DeleteAction>(slip.id, ())
        .acting_as_staff(&editor)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted.")
        .undo_url();
    assert!(restore.contains("/comments/undo/"), "{restore}");
    assert!(Comment::find_or_fail(slip.id).await?.deleted_at.is_some());
    app.halogen::<User>()
        .undo(&restore)
        .acting_as_staff(&moderator)
        .await
        .assert_not_found();
    app.halogen::<User>()
        .undo(&restore)
        .acting_as_staff(&editor)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notification(Notification::new("Undone.").status(Status::Success));
    assert_eq!(Comment::find_or_fail(slip.id).await?.deleted_at, None);

    let page = comments.page().acting_as_staff(&moderator).await.assert_halogen();
    let mut shown: Vec<i64> = page
        .prop(&format!("{}.records.data", comments.prop()))
        .and_then(Value::as_array)
        .expect("the post's comments")
        .iter()
        .filter_map(|record| record["id"].as_i64())
        .collect();
    shown.sort_unstable();
    assert_eq!(shown, [comment.id, slip.id]);
    Ok(())
}

#[laravel::test]
async fn a_comment_in_the_trash_leaves_its_posts_count_and_view(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let kept = pending_comment(&post).await?;
    let gone = pending_comment(&post).await?;
    trash(&app, gone.id).await?;

    // The posts list counts the comments that the website and the post's Comments page show.
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("records.data.0.comments_count", 1);
    let view = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    view.reload_only(&["lazyEntries.dates-words-and-comments"])
        .await
        .has_count("lazyEntries.dates-words-and-comments.values.comments", 1)
        .equals(
            "lazyEntries.dates-words-and-comments.values.comments.0.values.body",
            json!(kept.body),
        );
    Ok(())
}
