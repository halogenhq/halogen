//! The posts' bulk actions and built-in actions: "Publish selected" on the selected posts, Delete on
//! the selection, in the rows and on the edit page, and Edit, with their write events.

use crate::support::{ActingAsStaff, forge};
use app::admin::actions::PublishSelected;
use app::admin::resources::PostResource;
use app::models::{Post, Stage, User};
use halogen::action::{DeleteAction, DeleteBulkAction, EditAction};
use halogen::events::{ActionRan, BulkActionRan, FieldChange, RecordDeleted};
use halogen::testing::prelude::*;
use halogen::{Color, Notification, Status};
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_list_offers_the_bulk_actions_on_the_records_that_allow_them(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let contributor = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;
    let pitched = create!(Post::factory() { user: &contributor }).recycle(&forge).await?;
    let published = create!(Post::factory().published() { user: &editor })
        .recycle(&forge)
        .await?;

    // A published post is neither published again nor deleted.
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_bulk_action_visible::<PublishSelected>()
        .assert_action_has_label::<PublishSelected>("Publish selected")
        .equals("resource.table.toolbarActions.1.requiresConfirmation", true)
        .equals("resource.table.toolbarActions.1.deselectRecordsAfterCompletion", true)
        .assert_bulk_action_visible::<DeleteBulkAction>()
        .assert_action_has_color::<DeleteBulkAction>(Color::Danger)
        .equals(&format!("bulkActions.{}", pitched.id), ["publish-selected", "delete"])
        .equals("resource.table.toolbarActions.1.requiresVersion", true)
        .equals(&format!("recordVersions.{}", pitched.id), 0)
        .missing(&format!("bulkActions.{}", published.id))
        // Its row's cells write it, so the row carries its version all the same.
        .equals(&format!("recordVersions.{}", published.id), 0);

    // A contributor deletes their draft but waits for an editor to publish it.
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&contributor)
        .await
        .assert_halogen()
        .assert_bulk_action_hidden::<PublishSelected>()
        .assert_bulk_action_visible::<DeleteBulkAction>()
        .equals(&format!("bulkActions.{}", pitched.id), ["delete"]);
    Ok(())
}

#[laravel::test]
async fn publish_selected_reports_each_selected_post(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let contributor = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;
    let ready = create!(Post::factory().stage(Stage::Ready) { user: &author, title: "Ready" })
        .recycle(&forge)
        .await?;
    let draft = create!(Post::factory() { user: &author, title: "Draft" })
        .recycle(&forge)
        .await?;
    let published = create!(Post::factory().published() { user: &author })
        .recycle(&forge)
        .await?;
    let theirs = create!(Post::factory().stage(Stage::Ready) { user: &editor, title: "The editor's" })
        .recycle(&forge)
        .await?;
    let events = event::fake();

    // The author's published post is hidden from the action, the editor's out of their reach, and
    // the draft, which its review hasn't made ready, rejected for that reason, which the toast names
    // it by.
    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<PostResource, PublishSelected>([ready.id, draft.id, published.id, theirs.id], ())
        .acting_as_staff(&author)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notification(
            Notification::new("Publish selected: done for 1, skipped 3.")
                .body("Draft skipped: not ready. 2 skipped.")
                .status(Status::Warning),
        )
        .assert_partial()
        .assert_outcome(ready.id, Outcome::Succeeded)
        .assert_outcome(draft.id, Outcome::Rejected)
        .assert_outcome(published.id, Outcome::Rejected)
        .assert_outcome(theirs.id, Outcome::Rejected);
    let ready = Post::find_or_fail(ready.id).await?;
    assert!(ready.published && ready.stage == Stage::Ready);
    assert!(!Post::find_or_fail(draft.id).await?.published);
    assert!(!Post::find_or_fail(theirs.id).await?.published);

    assert_write_event::<BulkActionRan>(&events, |event| {
        event.panel == "/admin"
            && event.resource == "posts"
            && event.key == json!(ready.id)
            && event.actor == json!(author.id)
            && event.action == "publish-selected"
            && event.change("published")
                == Some(&FieldChange {
                    field: "published".into(),
                    old: json!(false),
                    new: json!(true),
                })
    });
    assert_eq!(
        events.dispatched::<BulkActionRan>().len(),
        1,
        "a skipped post dispatches nothing"
    );
    assert!(events.dispatched::<ActionRan>().is_empty());

    let pitched = create!(Post::factory().stage(Stage::Ready) { user: &contributor })
        .recycle(&forge)
        .await?;
    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<PostResource, PublishSelected>([pitched.id], ())
        .acting_as_staff(&contributor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Publish selected: done for 0, skipped 1.");
    assert!(!Post::find_or_fail(pitched.id).await?.published);
    Ok(())
}

#[laravel::test]
async fn publish_selected_rejects_a_post_changed_since_the_editor_selected_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let kept = create!(Post::factory().stage(Stage::Ready) { user: &author, title: "Kept" })
        .recycle(&forge)
        .await?;
    let rewritten = create!(Post::factory().stage(Stage::Ready) { user: &author, title: "Rewritten" })
        .recycle(&forge)
        .await?;
    let selected = [(kept.id, json!(0)), (rewritten.id, json!(0))];
    Post::find_or_fail(rewritten.id).await?.update().lock_version(1).await?;

    app.halogen()
        .tenant(&forge)
        .versions(selected)
        .call_bulk_action::<PostResource, PublishSelected>([kept.id, rewritten.id], ())
        .acting_as_staff(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notification(
            Notification::new("Publish selected: done for 1, skipped 1.")
                .body("Rewritten skipped: changed since you selected it.")
                .status(Status::Warning),
        )
        .assert_outcome(kept.id, Outcome::Succeeded)
        .assert_outcome(rewritten.id, Outcome::Rejected);
    assert!(Post::find_or_fail(kept.id).await?.published);
    assert!(!Post::find_or_fail(rewritten.id).await?.published);
    Ok(())
}

#[laravel::test]
async fn a_bulk_action_on_every_matching_record_follows_the_search(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let rust = create!(Post::factory() { user: &editor, title: "Rust tips" })
        .recycle(&forge)
        .await?;
    let laravel = create!(Post::factory() { user: &editor, title: "Laravel tips" })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .search(&rust.id.to_string())
        .call_bulk_action_on_matching::<PostResource, DeleteBulkAction>(())
        .acting_as_staff(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted 1.");
    app.assert_database_missing("posts", json!({ "id": rust.id })).await;
    app.assert_database_has("posts", json!({ "id": laravel.id })).await;

    // Publish selected runs on the posts as the editor saw them, which only the page's rows carry.
    app.halogen()
        .tenant(&forge)
        .search("laravel")
        .call_bulk_action_on_matching::<PostResource, PublishSelected>(())
        .acting_as_staff(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(
            Status::Danger,
            "Select the records on this page: this action runs on the records as you saw them.",
        );
    assert!(!Post::find_or_fail(laravel.id).await?.published);
    Ok(())
}

#[laravel::test]
async fn the_bulk_delete_deletes_each_record_and_dispatches_its_events(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let drafts = Post::factory()
        .for_(Post::user, &editor)
        .count(2)
        .recycle(&forge)
        .create()
        .await?;
    let events = event::fake();

    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<PostResource, DeleteBulkAction>(drafts.iter().map(|post| post.id), ())
        .acting_as_staff(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted 2.");
    for draft in &drafts {
        app.assert_database_missing("posts", json!({ "id": draft.id })).await;
        assert_write_event::<RecordDeleted>(&events, |event| event.key == json!(draft.id));
        assert_write_event::<BulkActionRan>(&events, |event| {
            event.key == json!(draft.id) && event.action == "delete" && event.changes.is_empty()
        });
    }
    Ok(())
}

#[laravel::test]
async fn an_unknown_bulk_action_is_missing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    app.post("/admin/forge/posts/bulk-actions/publish")
        .acting_as_staff(&editor)
        .json(json!({ "keys": [] }))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn the_rows_offer_edit_and_delete_where_the_policy_allows(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let draft = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let published = create!(Post::factory().published() { user: &editor })
        .recycle(&forge)
        .await?;
    let edit = |post: &Post| format!("http://localhost/admin/forge/posts/{}/edit", post.id);

    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("resource.table.recordActions.2.group.2.name", "edit")
        .equals("resource.table.recordActions.2.group.3.name", "delete")
        .equals(
            &format!("recordActions.{}.edit", draft.id),
            json!({ "url": edit(&draft) }),
        )
        .assert_record_action_visible::<DeleteAction>(draft.id)
        .equals(
            &format!("recordActions.{}.edit", published.id),
            json!({ "url": edit(&published) }),
        )
        .assert_record_action_hidden::<DeleteAction>(published.id);
    Ok(())
}

#[laravel::test]
async fn the_edit_page_deletes_the_record_and_goes_to_the_list(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let draft = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let events = event::fake();
    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(draft.id);

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, DeleteAction>(draft.id, ())
        .acting_as_staff(&editor)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notified(Status::Success, "Deleted.");
    app.assert_database_missing("posts", json!({ "id": draft.id })).await;
    assert_write_event::<RecordDeleted>(&events, |event| event.key == json!(draft.id));
    assert_write_event::<ActionRan>(&events, |event| {
        event.key == json!(draft.id) && event.action == "delete"
    });
    Ok(())
}

#[laravel::test]
async fn edit_leads_to_the_edit_page_of_the_records_the_policy_lets_the_user_update(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let moderator = User::factory()
        .has(User::publications, &forge)
        .moderator()
        .create()
        .await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, EditAction>(post.id, ())
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(app.halogen().tenant(&forge).edit_url::<PostResource>(post.id));
    // A moderator reads the posts and edits none.
    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, EditAction>(post.id, ())
        .acting_as_staff(&moderator)
        .await
        .assert_forbidden();
    Ok(())
}
