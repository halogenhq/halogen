//! The posts' bulk actions and built-in actions: "Publish selected" on the selected posts, Delete on
//! the selection, in the rows and on the edit page, and Edit, with their write events.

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
    let editor = User::factory().create().await?;
    let contributor = User::factory().contributor().create().await?;
    let pitched = create!(Post::factory() { user: &contributor }).await?;
    let published = create!(Post::factory().published() { user: &editor }).await?;

    // A published post is neither published again nor deleted.
    app.halogen()
        .index::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .assert_bulk_action_visible::<PublishSelected>()
        .assert_action_has_label::<PublishSelected>("Publish selected")
        .equals("resource.table.toolbarActions.1.requiresConfirmation", true)
        .equals("resource.table.toolbarActions.1.deselectRecordsAfterCompletion", true)
        .assert_bulk_action_visible::<DeleteBulkAction>()
        .assert_action_has_color::<DeleteBulkAction>(Color::Danger)
        .equals(&format!("bulkActions.{}", pitched.id), ["publish-selected", "delete"])
        .missing(&format!("bulkActions.{}", published.id));

    // A contributor deletes their draft but waits for an editor to publish it.
    app.halogen()
        .index::<PostResource>()
        .acting_as(&contributor)
        .await
        .assert_halogen()
        .assert_bulk_action_hidden::<PublishSelected>()
        .assert_bulk_action_visible::<DeleteBulkAction>()
        .equals(&format!("bulkActions.{}", pitched.id), ["delete"]);
    Ok(())
}

#[laravel::test]
async fn publish_selected_skips_the_posts_it_does_not_allow(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;
    let editor = User::factory().create().await?;
    let contributor = User::factory().contributor().create().await?;
    let ready = create!(Post::factory().stage(Stage::Ready) { user: &author, title: "Ready" }).await?;
    let draft = create!(Post::factory() { user: &author, title: "Draft" }).await?;
    let published = create!(Post::factory().published() { user: &author }).await?;
    let theirs = create!(Post::factory().stage(Stage::Ready) { user: &editor, title: "The editor's" }).await?;
    let events = event::fake();

    // The author's published post is hidden from the action, the editor's out of their reach, and
    // the draft, which its review hasn't made ready, skipped for that reason.
    app.halogen()
        .call_bulk_action::<PostResource, PublishSelected>([ready.id, draft.id, published.id, theirs.id], ())
        .acting_as(&author)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notification(
            Notification::new("Publish selected: done for 1, skipped 3.")
                .body("1 skipped: not ready.")
                .status(Status::Warning),
        );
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

    let pitched = create!(Post::factory().stage(Stage::Ready) { user: &contributor }).await?;
    app.halogen()
        .call_bulk_action::<PostResource, PublishSelected>([pitched.id], ())
        .acting_as(&contributor)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Publish selected: done for 0, skipped 1.");
    assert!(!Post::find_or_fail(pitched.id).await?.published);
    Ok(())
}

#[laravel::test]
async fn a_bulk_action_on_every_matching_record_follows_the_search(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let rust = create!(Post::factory().stage(Stage::Ready) { user: &editor, title: "Rust tips" }).await?;
    let laravel = create!(Post::factory().stage(Stage::Ready) { user: &editor, title: "Laravel tips" }).await?;

    app.halogen()
        .search("rust")
        .call_bulk_action_on_matching::<PostResource, PublishSelected>(())
        .acting_as(&editor)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Publish selected: done for 1.");
    assert!(Post::find_or_fail(rust.id).await?.published);
    assert!(!Post::find_or_fail(laravel.id).await?.published);
    Ok(())
}

#[laravel::test]
async fn the_bulk_delete_deletes_each_record_and_dispatches_its_events(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let drafts = Post::factory().for_(Post::user, &editor).count(2).create().await?;
    let events = event::fake();

    app.halogen()
        .call_bulk_action::<PostResource, DeleteBulkAction>(drafts.iter().map(|post| post.id), ())
        .acting_as(&editor)
        .from("/admin/posts")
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
    let editor = User::factory().create().await?;
    app.post("/admin/posts/bulk-actions/publish")
        .acting_as(&editor)
        .json(json!({ "keys": [] }))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn the_rows_offer_edit_and_delete_where_the_policy_allows(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let draft = create!(Post::factory() { user: &editor }).await?;
    let published = create!(Post::factory().published() { user: &editor }).await?;
    let edit = |post: &Post| format!("http://localhost/admin/posts/{}/edit", post.id);

    app.halogen()
        .index::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .equals("resource.table.recordActions.1.group.2.name", "edit")
        .equals("resource.table.recordActions.1.group.3.name", "delete")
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
    let editor = User::factory().create().await?;
    let draft = create!(Post::factory() { user: &editor }).await?;
    let events = event::fake();
    let edit = app.halogen().edit_url::<PostResource>(draft.id);

    app.halogen()
        .call_action::<PostResource, DeleteAction>(draft.id, ())
        .acting_as(&editor)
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
    let editor = User::factory().create().await?;
    let moderator = User::factory().moderator().create().await?;
    let post = create!(Post::factory() { user: &editor }).await?;

    app.halogen()
        .call_action::<PostResource, EditAction>(post.id, ())
        .acting_as(&editor)
        .await
        .assert_redirect_to(app.halogen().edit_url::<PostResource>(post.id));
    // A moderator reads the posts and edits none.
    app.halogen()
        .call_action::<PostResource, EditAction>(post.id, ())
        .acting_as(&moderator)
        .await
        .assert_forbidden();
    Ok(())
}
