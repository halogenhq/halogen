//! Bulk actions and the built-in actions (P8): "Publish selected" on the selected posts, the
//! built-in Delete in the rows, the selection and the edit page's header, and their write events.

use app::admin::actions::PublishSelected;
use app::admin::resources::{CategoryResource, PostResource, UserResource};
use app::models::{Category, Post, User};
use halogen::Status;
use halogen::action::{DeleteAction, DeleteBulkAction, EditAction};
use halogen::events::{ActionRan, BulkActionRan, FieldChange, RecordDeleted};
use halogen::testing::prelude::*;
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_list_offers_the_bulk_actions_on_the_records_that_allow_them(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let draft = create!(Post::factory() { user: &ann }).await?;
    let published = create!(Post::factory().published() { user: &ann }).await?;
    let bobs = create!(Post::factory() { user: &bob }).await?;

    app.halogen()
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .equals("resource.table.toolbarActions.0.name", "publish-selected")
        .equals("resource.table.toolbarActions.0.label", "Publish selected")
        .equals("resource.table.toolbarActions.0.requiresConfirmation", true)
        .equals("resource.table.toolbarActions.0.deselectRecordsAfterCompletion", true)
        .equals("resource.table.toolbarActions.1.name", "delete")
        .equals("resource.table.toolbarActions.1.color", "danger")
        .equals(&format!("bulkActions.{}", draft.id), ["publish-selected", "delete"])
        .missing(&format!("bulkActions.{}", published.id))
        .missing(&format!("bulkActions.{}", bobs.id));
    Ok(())
}

#[laravel::test]
async fn a_bulk_action_group_offers_its_actions_in_one_menu(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let bob = User::factory().create().await?;

    app.halogen()
        .index::<UserResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .missing("resource.table.toolbarActions.0.name")
        .equals("resource.table.toolbarActions.0.group.0.name", "delete")
        .equals(&format!("bulkActions.{}", bob.id), ["delete"]);
    app.halogen()
        .call_bulk_action::<UserResource, DeleteBulkAction>([bob.id], ())
        .acting_as(&admin)
        .from("/admin/users")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted 1.");
    app.assert_database_missing("users", json!({ "id": bob.id })).await;
    Ok(())
}

#[laravel::test]
async fn publish_selected_skips_the_posts_it_does_not_allow(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let draft = create!(Post::factory() { user: &ann, title: "Draft" }).await?;
    let published = create!(Post::factory().published() { user: &ann }).await?;
    let bobs = create!(Post::factory() { user: &bob, title: "Bob's draft" }).await?;
    let events = event::fake();

    app.halogen()
        .call_bulk_action::<PostResource, PublishSelected>([draft.id, published.id, bobs.id], ())
        .acting_as(&ann)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notified(Status::Warning, "Publish selected: done for 1, skipped 2.");
    assert!(Post::find_or_fail(draft.id).await?.published);
    assert!(!Post::find_or_fail(bobs.id).await?.published);

    assert_write_event::<BulkActionRan>(&events, |event| {
        event.panel == "/admin"
            && event.resource == "posts"
            && event.key == json!(draft.id)
            && event.actor == json!(ann.id)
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

    app.halogen()
        .call_bulk_action::<PostResource, PublishSelected>([bobs.id], ())
        .acting_as(&ann)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Publish selected: done for 0, skipped 1.");
    Ok(())
}

#[laravel::test]
async fn a_bulk_action_on_every_matching_record_follows_the_search(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let rust = create!(Post::factory() { user: &ann, title: "Rust tips" }).await?;
    let laravel = create!(Post::factory() { user: &ann, title: "Laravel tips" }).await?;

    app.halogen()
        .search("rust")
        .call_bulk_action_on_matching::<PostResource, PublishSelected>(())
        .acting_as(&ann)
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
    let ann = User::factory().create().await?;
    let drafts = Post::factory().for_(Post::user, &ann).count(2).create().await?;
    let events = event::fake();

    app.halogen()
        .call_bulk_action::<PostResource, DeleteBulkAction>(drafts.iter().map(|post| post.id), ())
        .acting_as(&ann)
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
    let ann = User::factory().create().await?;
    for url in [
        "/admin/posts/bulk-actions/publish",
        "/admin/users/bulk-actions/publish-selected",
    ] {
        app.post(url)
            .acting_as(&ann)
            .json(json!({ "keys": [] }))
            .await
            .assert_not_found();
    }
    Ok(())
}

#[laravel::test]
async fn the_rows_offer_edit_and_delete_where_the_policy_allows(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let draft = create!(Post::factory() { user: &ann }).await?;
    let published = create!(Post::factory().published() { user: &ann }).await?;
    let edit = |post: &Post| format!("http://localhost/admin/posts/{}/edit", post.id);

    app.halogen()
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .equals(
            &format!("recordActions.{}.edit", draft.id),
            json!({ "url": edit(&draft) }),
        )
        .equals(&format!("recordActions.{}.delete", draft.id), json!({}))
        .equals(
            &format!("recordActions.{}.edit", published.id),
            json!({ "url": edit(&published) }),
        )
        .missing(&format!("recordActions.{}.delete", published.id));

    // A resource without its own record actions shows Edit and Delete in each row's menu.
    app.halogen()
        .index::<UserResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .equals("resource.table.recordActions.0.group.0.name", "edit")
        .equals("resource.table.recordActions.0.group.1.name", "delete");
    // One without its own bulk actions offers Delete on the selection.
    app.halogen()
        .index::<CategoryResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .equals("resource.table.toolbarActions.0.name", "delete");
    Ok(())
}

#[laravel::test]
async fn the_edit_page_deletes_the_record_and_goes_to_the_list(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let draft = create!(Post::factory() { user: &ann }).await?;
    let events = event::fake();
    let edit = app.halogen().edit_url::<PostResource>(draft.id);

    app.halogen()
        .call_action::<PostResource, DeleteAction>(draft.id, ())
        .acting_as(&ann)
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
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let own = create!(Post::factory() { user: &ann }).await?;
    let bobs = create!(Post::factory().published() { user: &bob }).await?;

    app.halogen()
        .call_action::<PostResource, EditAction>(own.id, ())
        .acting_as(&ann)
        .await
        .assert_redirect_to(app.halogen().edit_url::<PostResource>(own.id));
    app.halogen()
        .call_action::<PostResource, EditAction>(bobs.id, ())
        .acting_as(&ann)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn a_category_shows_in_a_modal_from_its_row(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    Category::create().name("News").slug("news").await?;

    app.halogen()
        .index::<CategoryResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("resource.table.recordActions.0.group.0.name", "view")
        .equals("resource.table.recordActions.0.group.0.inModal", true)
        .missing("resource.table.recordActions.0.group.1.inModal")
        .equals(
            "recordActions.news.view",
            json!({ "url": "http://localhost/admin/categories/news" }),
        );
    Ok(())
}
