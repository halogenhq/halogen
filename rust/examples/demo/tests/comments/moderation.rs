//! `Approve`, whose modal shows the comment whole, and `MarkAsSpam`, one click per comment, joined in
//! one button group, and their bulk group: moderators, editors and admins run them, and the others
//! see why they can't. "Pending" in the list's header leads them back to the queue with its count.

use app::admin::actions::{Approve, ApproveSelected, MarkAsSpam, MarkSelectedAsSpam};
use app::admin::resources::CommentResource;
use app::models::{Comment, CommentStatus, Role, User};
use halogen::action::DeleteBulkAction;
use halogen::testing::prelude::*;
use halogen::{Color, Notification, NotificationAction, Status, schema};
use laravel::testing::prelude::*;

use crate::support::{draft, forge, pending_comment, staff};

#[laravel::test]
async fn a_moderator_approves_a_comment_they_read_or_marks_it_in_one_click(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let kind = pending_comment(&post).await?;
    let rude = pending_comment(&post).await?;

    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .equals("resource.table.recordActions.0.buttonGroup", true)
        .equals("resource.table.recordActions.0.group.0.name", "approve")
        .equals("resource.table.recordActions.0.group.0.view", "iconButton")
        .equals("resource.table.recordActions.0.group.0.tooltip", "Show on the website")
        .equals("resource.table.recordActions.0.group.0.requiresConfirmation", false)
        .equals("resource.table.recordActions.0.group.0.keyBindings", "a")
        .equals(
            "resource.table.recordActions.0.group.0.modalSubmitActionLabel",
            "Approve",
        )
        .equals("resource.table.recordActions.0.group.0.modalIconColor", "success")
        .equals("resource.table.recordActions.0.group.0.recordModal", true)
        .equals(
            "resource.table.recordActions.0.group.0.modalContent.components.0.name",
            "body",
        )
        .assert_action_has_label::<MarkAsSpam>("Mark as spam")
        .assert_action_has_color::<MarkAsSpam>(Color::Warning)
        .equals("resource.table.recordActions.0.group.1.view", "iconButton")
        .equals(
            "resource.table.recordActions.0.group.1.tooltip",
            "Hide from the website as spam",
        )
        .equals("resource.table.recordActions.1.group.0.name", "edit")
        .equals("resource.table.recordActions.1.group.1.name", "delete")
        .assert_record_action_visible::<Approve>(kind.id)
        .assert_record_action_visible::<MarkAsSpam>(kind.id);

    // The modal shows the comment that the list's row cuts short, under the run's authorization.
    let modal = app
        .halogen()
        .tenant(&forge)
        .action_modal::<CommentResource, Approve>(kind.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_action_modal();
    assert_eq!(modal.heading, Some(format!("Approve {}'s comment?", kind.author_name)));
    assert_eq!(modal.content.unwrap().values["body"], kind.body);

    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, Approve>(kind.id, ())
        .acting_as_past_challenge(&moderator)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Comment approved.");
    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, MarkAsSpam>(rude.id, ())
        .acting_as_past_challenge(&moderator)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Comment marked as spam.");
    assert_eq!(Comment::find_or_fail(kind.id).await?.status, CommentStatus::Approved);
    assert_eq!(Comment::find_or_fail(rude.id).await?.status, CommentStatus::Spam);

    // Each tab offers the actions that move a comment out of it.
    app.halogen()
        .tenant(&forge)
        .query([("tab", "approved")])
        .index::<CommentResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<Approve>(kind.id)
        .assert_record_action_visible::<MarkAsSpam>(kind.id);
    app.halogen()
        .tenant(&forge)
        .query([("tab", "spam")])
        .index::<CommentResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .assert_record_action_visible::<Approve>(rude.id)
        .assert_record_action_hidden::<MarkAsSpam>(rude.id);
    Ok(())
}

#[laravel::test]
async fn pending_in_the_header_leads_a_moderator_back_to_the_queue_with_its_count_after_the_page(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let pending = [pending_comment(&post).await?, pending_comment(&post).await?];
    let list = || {
        app.halogen()
            .tenant(&forge)
            .index::<CommentResource>()
            .acting_as_past_challenge(&moderator)
    };

    let response = list().await;
    let page = response.assert_halogen();
    page.equals("headerActions.0.name", "pending")
        .equals("headerActions.0.label", "Pending")
        .missing("headerActions.0.view")
        .equals("headerActions.0.countBadge", true)
        .missing("actionStates.pending.badge")
        .missing("actionBadges");
    let url = page.prop("actionStates.pending.url").and_then(|url| url.as_str());
    assert_eq!(url, Some("http://localhost/admin/forge/comments?tab=pending"));
    page.deferred("default", &["tabCounts", "actionBadges"])
        .load_deferred_props()
        .await
        .equals(
            "actionBadges",
            json!({ "pending": { "label": "2", "color": "warning" } }),
        );

    // The count is read on each visit, and an empty queue has none.
    for mut comment in pending {
        comment.update().status(CommentStatus::Approved).await?;
    }
    list()
        .await
        .assert_halogen()
        .has("actionStates.pending.url")
        .load_deferred_props()
        .await
        .equals("actionBadges", json!({}));

    // A viewer, who moderates nothing, isn't led to the queue.
    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_past_challenge(&staff(Role::Viewer).await?)
        .await
        .assert_halogen()
        .missing("actionStates.pending")
        .deferred("default", &["tabCounts"]);
    Ok(())
}

#[laravel::test]
async fn others_see_mark_as_spam_disabled_with_the_reason(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = pending_comment(&post).await?;

    for role in [Role::Viewer, Role::Author] {
        let member = staff(role).await?;
        app.halogen()
            .tenant(&forge)
            .index::<CommentResource>()
            .acting_as_past_challenge(&member)
            .await
            .assert_halogen()
            .assert_record_action_hidden::<Approve>(comment.id)
            .assert_record_action_disabled::<MarkAsSpam>(
                comment.id,
                Some("Only moderators and editors moderate comments."),
            );
        app.halogen()
            .tenant(&forge)
            .call_action::<CommentResource, MarkAsSpam>(comment.id, ())
            .acting_as_past_challenge(&member)
            .await
            .assert_forbidden();
    }
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Pending);
    Ok(())
}

#[laravel::test]
async fn the_bulk_group_moderates_the_selection(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comments = [
        pending_comment(&post).await?,
        pending_comment(&post).await?,
        pending_comment(&post).await?,
    ];
    let [first, second, third] = comments.map(|comment| comment.id);

    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("resource.table.toolbarActions.0.group.0.name", "approve-selected")
        .equals("resource.table.toolbarActions.0.group.1.name", "mark-selected-as-spam")
        .equals("resource.table.toolbarActions.0.group.2.name", "delete")
        .assert_bulk_action_visible::<ApproveSelected>()
        .assert_bulk_action_visible::<MarkSelectedAsSpam>()
        .assert_bulk_action_visible::<DeleteBulkAction>();

    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<CommentResource, ApproveSelected>([first, second], ())
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/comments")
        .await
        .assert_redirect_back();
    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<CommentResource, MarkSelectedAsSpam>([second, third], ())
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/comments")
        .await
        .assert_redirect_back();
    let status = |id| async move { Ok::<_, laravel::Error>(Comment::find_or_fail(id).await?.status) };
    assert_eq!(status(first).await?, CommentStatus::Approved);
    assert_eq!(status(second).await?, CommentStatus::Spam);
    assert_eq!(status(third).await?, CommentStatus::Spam);

    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<CommentResource, DeleteBulkAction>([second, third], ())
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted 2.");
    for id in [second, third] {
        assert!(
            Comment::find_or_fail(id).await?.deleted_at.is_some(),
            "the comment {id} is in the trash"
        );
    }
    Ok(())
}

#[laravel::test]
async fn a_toasts_button_runs_approve_under_its_policy(app: Application) -> laravel::Result<()> {
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = pending_comment(&post).await?;
    // A listener that the comment's request ran would build the toast under The Forge.
    let approve = app
        .halogen::<User>()
        .tenant(&forge().await?)
        .scope(async || NotificationAction::new("Approve").run::<CommentResource, Approve>(&comment.id))
        .await?
        .close();
    let toast = schema::Notification::from(Notification::new("New comment").actions([approve]));
    let url = toast.actions[0].run_url.clone().unwrap_or_default();
    assert_eq!(
        url,
        format!("http://localhost/admin/forge/comments/{}/actions/approve", comment.id)
    );
    assert!(toast.actions[0].close);

    // The button posts to the action's own endpoint, which refuses whom its policy refuses.
    let author = staff(Role::Author).await?;
    app.post(&url)
        .acting_as_past_challenge(&author)
        .json(json!({}))
        .await
        .assert_forbidden();
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Pending);

    let moderator = staff(Role::Moderator).await?;
    app.post(&url)
        .acting_as_past_challenge(&moderator)
        .json(json!({}))
        .from("/admin/forge/comments")
        .await
        .assert_redirect_back();
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Approved);
    Ok(())
}

#[laravel::test]
async fn the_row_shows_a_moderation_at_once_unless_the_run_is_refused(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mut moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = pending_comment(&post).await?;
    let other = pending_comment(&post).await?;

    // Approve and Mark as spam say what they write, which each row shows while they run, and the
    // runs carry the row's version.
    let queue = app
        .halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_past_challenge(&moderator)
        .await;
    let page = queue.assert_halogen();
    let moderation = page
        .prop("resource.table.recordActions.0.group")
        .expect("the queue's moderation actions")
        .clone();
    assert_eq!(moderation[0]["optimistic"], json!({ "status": "approved" }));
    assert_eq!(moderation[1]["optimistic"], json!({ "status": "spam" }));
    let row = page
        .prop(&format!("recordActions.{}", comment.id))
        .expect("the comment's row")
        .clone();
    let version = row["approve"]["version"].clone();
    assert!(!version.is_null(), "{row}");
    let other_version = page
        .prop(&format!("recordActions.{}.approve.version", other.id))
        .expect("the other row's version")
        .clone();

    // A colleague marked the comment as spam since: the approval is refused, and the row shows the
    // comment as the colleague left it.
    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, MarkAsSpam>(comment.id, ())
        .acting_as_past_challenge(&staff(Role::Editor).await?)
        .await
        .assert_redirect();
    app.halogen()
        .tenant(&forge)
        .versions([(comment.id, version)])
        .call_action::<CommentResource, Approve>(comment.id, ())
        .acting_as_past_challenge(&moderator)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The comment changed since you opened it.");
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Spam);

    // A moderator moved to another desk while the queue was open is refused, and the page shows the
    // refusal as the toast of the row that rolls back.
    moderator.update().role(Role::Author).await?;
    app.halogen()
        .tenant(&forge)
        .versions([(other.id, other_version)])
        .call_action::<CommentResource, Approve>(other.id, ())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_forbidden();
    assert_eq!(Comment::find_or_fail(other.id).await?.status, CommentStatus::Pending);
    Ok(())
}
