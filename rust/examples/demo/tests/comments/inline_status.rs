//! The status column, a select in each row of the queue that writes the comment's status through
//! its form field, under the policy's `update` and the row's version, read-only on a deleted comment,
//! and whose write reloads its row alone.

use app::admin::actions::MarkAsSpam;
use app::admin::resources::CommentResource;
use app::models::{Comment, CommentStatus, Role};
use halogen::action::DeleteAction;
use halogen::events::RecordUpdated;
use halogen::testing::prelude::*;
use halogen::{Status, testing::assert_write_event};
use laravel::event;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::ActingAsStaff;
use crate::support::{draft, forge, pending_comment, staff};

/// The comment's version as its row in the queue carries it, which the status's write sends.
async fn row_version(app: &Application, moderator: &app::models::User, comment: &Comment) -> Value {
    let forge = forge().await.expect("The Forge");
    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_staff(moderator)
        .await
        .assert_halogen()
        .prop(&format!("recordVersions.{}", comment.id))
        .cloned()
        .expect("the row's version")
}

#[laravel::test]
async fn a_moderator_changes_a_comments_status_in_its_row(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = pending_comment(&post).await?;

    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .equals("resource.table.columns.2.component", "SelectColumn")
        .equals("resource.table.columns.2.name", "status")
        .equals(
            "resource.table.columns.2.options",
            json!([
                { "value": "pending", "label": "Pending" },
                { "value": "approved", "label": "Approved" },
                { "value": "spam", "label": "Spam" },
            ]),
        )
        .missing("records.data.0.$cells.status");

    let version = row_version(&app, &moderator, &comment).await;
    let events = event::fake();
    app.halogen()
        .tenant(&forge)
        .versions([(comment.id, version)])
        .update_column::<CommentResource, _>(comment.id, Comment::status, CommentStatus::Approved)
        .acting_as_staff(&moderator)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notified(Status::Success, "Comment saved");
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Approved);
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.key == json!(comment.id)
            && event
                .change("status")
                .is_some_and(|change| change.old == "pending" && change.new == "approved")
    });
    Ok(())
}

#[laravel::test]
async fn a_writer_may_not_change_a_status_nor_a_moderator_choose_another_value(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let writer = staff(Role::Author).await?;
    let post = draft(&writer, "Rust 2027").await?;
    let comment = pending_comment(&post).await?;

    // The cell rolls back on the refusal, which the page shows as a toast.
    app.halogen()
        .tenant(&forge)
        .update_column::<CommentResource, _>(comment.id, Comment::status, CommentStatus::Approved)
        .acting_as_staff(&writer)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .update_column::<CommentResource, _>(comment.id, Comment::status, "deleted")
        .acting_as_staff(&staff(Role::Moderator).await?)
        .header("accept", "application/json")
        .await
        .assert_halogen_invalid(&["status"]);
    app.halogen()
        .tenant(&forge)
        .update_column::<CommentResource, _>(comment.id, Comment::author_name, "Spammer")
        .acting_as_staff(&staff(Role::Moderator).await?)
        .await
        .assert_not_found();
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Pending);
    Ok(())
}

#[laravel::test]
async fn a_status_changed_since_the_queue_loaded_is_kept(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let colleague = staff(Role::Editor).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = pending_comment(&post).await?;
    let version = row_version(&app, &moderator, &comment).await;

    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, MarkAsSpam>(comment.id, ())
        .acting_as_staff(&colleague)
        .await
        .assert_redirect();

    app.halogen()
        .tenant(&forge)
        .versions([(comment.id, version)])
        .update_column::<CommentResource, _>(comment.id, Comment::status, CommentStatus::Approved)
        .acting_as_staff(&moderator)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The comment changed since you opened it.");
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Spam);
    Ok(())
}

#[laravel::test]
async fn a_deleted_comments_status_select_is_disabled_and_keeps_its_value(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = pending_comment(&post).await?;
    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, DeleteAction>(comment.id, ())
        .acting_as_staff(&moderator)
        .from("/admin/forge/comments")
        .await
        .assert_redirect();

    app.halogen()
        .tenant(&forge)
        .query([("filter[trashed]", "0")])
        .index::<CommentResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .equals("records.data.0.id", comment.id)
        .equals("records.data.0.$cells.status", json!({ "disabled": true }));
    app.halogen()
        .tenant(&forge)
        .update_column::<CommentResource, _>(comment.id, Comment::status, CommentStatus::Approved)
        .acting_as_staff(&moderator)
        .await
        .assert_forbidden();
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Pending);
    Ok(())
}

#[laravel::test]
async fn a_status_write_reloads_the_comments_row_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = pending_comment(&post).await?;
    pending_comment(&post).await?;
    let version = row_version(&app, &moderator, &comment).await;
    let assets = app
        .get("/admin/forge/comments")
        .acting_as_staff(&moderator)
        .await
        .assert_inertia()
        .page()
        .version
        .clone();

    // The pending tab no longer lists the approved comment, yet its row comes back, with its status
    // and version, for the browser to put in place of the one it holds.
    let response = app
        .halogen()
        .tenant(&forge)
        .versions([(comment.id, version.clone())])
        .update_column::<CommentResource, _>(comment.id, Comment::status, CommentStatus::Approved)
        .acting_as_staff(&moderator)
        .header("x-inertia", "true")
        .header("x-inertia-version", assets)
        .header("x-inertia-partial-component", "Halogen/Resources/Index")
        .header(
            "x-inertia-partial-data",
            "records,can,recordUrls,recordActions,bulkActions,recordVersions,tabCounts",
        )
        .from("/admin/forge/comments?tab=pending")
        .follow_redirects()
        .await;
    let row = response.assert_halogen_partial_reload();
    row.has_count("records.data", 1)
        .equals("records.data.0.id", comment.id)
        .equals("records.data.0.status", "approved")
        .has(&format!("can.{}", comment.id));
    assert_ne!(row.prop(&format!("recordVersions.{}", comment.id)), Some(&version));
    Ok(())
}
