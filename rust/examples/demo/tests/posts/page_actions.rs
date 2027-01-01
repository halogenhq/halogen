//! The actions in the posts' page headers and table toolbar: Publish, Change author and Open original
//! on the edit and View pages, Share preview and Add comment on the View page, and on the list "Sync partner feed" and
//! the import in the header, with the export beside the bulk actions.

use crate::support::{forge, staff};
use app::admin::actions::{ChangeAuthor, Publish, PublishInput, PublishSelected, SharePreview, SyncPartnerFeed};
use app::admin::resources::PostResource;
use app::models::{ActivityEntry, DatabaseNotification, Post, Role, Stage};
use halogen::action::{ActionName, DeleteAction};
use halogen::testing::prelude::*;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn the_edit_header_offers_publish_to_an_editor_and_not_to_a_contributor(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let contributor = staff(Role::Contributor).await?;
    let draft = create!(Post::factory() { user: &contributor, stage: Stage::Draft })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(draft.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .assert_header_action_visible::<Publish>()
        .assert_header_action_visible::<ChangeAuthor>()
        .assert_header_action_visible::<DeleteAction>()
        .equals("headerActions.2.name", "preview")
        .missing("actionStates.open-original");

    // The contributor's own draft waits for an editor, who publishes it and hands it over.
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(draft.id)
        .acting_as_past_challenge(&contributor)
        .await
        .assert_halogen()
        .assert_header_action_hidden::<Publish>()
        .assert_header_action_hidden::<ChangeAuthor>()
        .assert_header_action_visible::<DeleteAction>();
    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Publish>(draft.id, PublishInput { published_at: None })
        .acting_as_past_challenge(&contributor)
        .await
        .assert_forbidden();
    assert!(!Post::find_or_fail(draft.id).await?.published);
    Ok(())
}

#[laravel::test]
async fn the_view_header_offers_the_post_actions_and_add_comment(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let syndicated = create!(Post::factory() {
        user: &editor,
        canonical_url: Some("https://blog.example.org/ownership".to_owned()),
    })
    .recycle(&forge)
    .await?;

    let add_comment = format!(
        "http://localhost/admin/forge/comments/create?fill%5Bpost_id%5D={}",
        syndicated.id
    );
    app.halogen()
        .tenant(&forge)
        .show::<PostResource>(syndicated.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .assert_header_action_visible::<Publish>()
        .assert_header_action_visible::<ChangeAuthor>()
        .equals("actionStates.open-original.url", "https://blog.example.org/ownership")
        .equals("actionStates.add-comment.url", add_comment);
    Ok(())
}

#[laravel::test]
async fn a_shared_preview_is_on_the_page_that_the_run_leads_to_and_kept_nowhere(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let draft = create!(Post::factory() { user: &editor, stage: Stage::Draft })
        .recycle(&forge)
        .await?;
    let kept = DatabaseNotification::query().count().await?;

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, SharePreview>(draft.id, ())
        .acting_as_past_challenge(&editor)
        .from(&format!("/admin/forge/posts/{}", draft.id))
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/View")
        .flash("revealedValues.title", "Preview link")
        .flash("revealedValues.values.0.label", "Link");

    let entries = ActivityEntry::query()
        .filter(ActivityEntry::event.eq("share-preview"))
        .get()
        .await?;
    assert_eq!(entries.len(), 1);
    assert!(entries[0].changes.is_empty(), "the log tells of the run alone");
    assert_eq!(DatabaseNotification::query().count().await?, kept);
    Ok(())
}

#[laravel::test]
async fn the_list_offers_the_partner_feed_and_the_import_above_it_and_the_export_beside_the_bulk_actions(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let contributor = staff(Role::Contributor).await?;

    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("headerActions.0.name", "sync-partner-feed")
        .equals("headerActions.0.label", "Sync partner feed")
        .equals("headerActions.0.resourceAction", true)
        .equals("headerActions.1.name", "import")
        .assert_header_action_visible::<SyncPartnerFeed>()
        .equals("resource.table.toolbarActions.0.name", "export")
        .equals("actionStates.export", json!({}))
        .equals("resource.table.toolbarActions.1.name", PublishSelected::NAME);

    // Only the editors sync the feed; every writer imports and exports.
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&contributor)
        .await
        .assert_halogen()
        .assert_header_action_hidden::<SyncPartnerFeed>()
        .equals("actionStates.import", json!({}))
        .equals("actionStates.export", json!({}));

    // A viewer, who writes no post, reads a list without its import or its toolbar.
    let viewer = staff(Role::Viewer).await?;
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&viewer)
        .await
        .assert_halogen()
        .missing("actionStates.import")
        .missing("actionStates.export");

    // The create page's header shows nothing.
    app.halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("headerActions", json!([]));
    Ok(())
}

#[laravel::test]
async fn syncing_the_partner_feed_files_new_articles_and_updates_the_filed_ones(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let filed = create!(Post::factory() {
        user: &editor,
        title: "Ownership, slowly",
        canonical_url: Some("https://blog.example.org/ownership".to_owned()),
    })
    .recycle(&forge)
    .await?;
    let http = client::fake()
        .with(
            "partners.theforge.example/feed.json",
            json!([
                { "title": "Ownership in practice", "url": "https://blog.example.org/ownership", "excerpt": "Borrowing, revisited." },
                { "title": "Async traits land", "url": "https://blog.example.org/async-traits", "excerpt": null },
            ]),
        )
        .prevent_stray_requests();

    app.halogen()
        .tenant(&forge)
        .call_resource_action::<PostResource, SyncPartnerFeed>(())
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .flash("toasts.0.title", "Synced the partner feed: 1 new, 1 updated")
        .flash("toasts.0.status", "success");
    http.assert_sent_count(1);
    let updated = Post::find_or_fail(filed.id).await?;
    assert_eq!(updated.title, "Ownership in practice");
    assert_eq!(updated.excerpt.as_deref(), Some("Borrowing, revisited."));
    let new = Post::query()
        .filter(Post::canonical_url.eq("https://blog.example.org/async-traits"))
        .first()
        .await?
        .expect("the new article is filed");
    assert_eq!(
        (new.user_id, new.title.as_str(), new.published),
        (editor.id, "Async traits land", false)
    );
    Ok(())
}

#[laravel::test]
async fn a_partner_feed_that_doesnt_answer_files_nothing_and_says_so(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let http = client::fake()
        .with("partners.theforge.example/feed.json", 503)
        .prevent_stray_requests();

    app.halogen()
        .tenant(&forge)
        .call_resource_action::<PostResource, SyncPartnerFeed>(())
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .flash("toasts.0.title", "The partners' feed doesn't answer. Try again later.")
        .flash("toasts.0.status", "danger");
    http.assert_sent_count(1);
    assert_eq!(Post::query().count().await?, 0);
    Ok(())
}
