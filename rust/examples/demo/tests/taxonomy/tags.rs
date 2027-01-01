//! Tags: a simple resource, whose list creates and edits them in its modal, with no create or edit
//! page. The editors curate them; writers only tag their posts.

use app::admin::resources::TagResource;
use app::models::{Role, Tag};
use halogen::Status;
use halogen::macro_support::ResourceCapabilities;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{forge, staff};

const LIST: &str = "/admin/forge/tags";

fn tag(name: &str, handle: &str) -> FormData<Tag> {
    FormData::new().set(Tag::name, name).set(Tag::handle, handle)
}

#[laravel::test]
async fn the_list_creates_and_edits_tags_in_its_modal(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let rust = create!(Tag::factory() { name: "Rust", handle: "rust" })
        .recycle(&forge)
        .await?;

    // There is no create or edit page: the list's URL opens its modal, where `create` and `edit` go.
    app.get("/admin/forge/tags/create")
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();
    app.get(format!("/admin/forge/tags/{}/edit", rust.id))
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();
    assert_eq!(
        app.halogen().tenant(&forge).create_url::<TagResource>(),
        "/admin/forge/tags?create=1"
    );
    assert_eq!(
        app.halogen().tenant(&forge).edit_url::<TagResource>(rust.id),
        format!("/admin/forge/tags?edit={}", rust.id)
    );
    let list = app
        .halogen()
        .tenant(&forge)
        .index::<TagResource>()
        .acting_as_past_challenge(&editor)
        .await;
    let page = list.assert_halogen();
    page.equals("simple", true).missing("recordModal");
    page.reload_only(&["recordModal"])
        .await
        .has("recordModal")
        .missing("recordModal.record");
    app.halogen()
        .tenant(&forge)
        .create::<TagResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .has("recordModal")
        .missing("recordModal.record");
    app.halogen()
        .tenant(&forge)
        .edit::<TagResource>(rust.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("recordModal.record.name", "Rust")
        .equals("recordModal.record.handle", "rust")
        .has("recordModal.record.$version");

    // A save goes back to the list, which reloads its records.
    app.halogen()
        .tenant(&forge)
        .store::<TagResource>(tag("WebAssembly", "webassembly"))
        .acting_as_past_challenge(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    app.halogen()
        .tenant(&forge)
        .update::<TagResource>(rust.id, tag("Rust", "rustlang"))
        .acting_as_past_challenge(&editor)
        .from(LIST)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notified(Status::Success, "Tag saved");
    app.assert_database_has("post_tags", json!({ "name": "WebAssembly", "handle": "webassembly" }))
        .await;
    app.assert_database_has("post_tags", json!({ "id": rust.id, "handle": "rustlang" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn the_editors_curate_the_tags(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let contributor = staff(Role::Contributor).await?;
    let rust = create!(Tag::factory() { name: "Rust", handle: "rust" })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .index::<TagResource>()
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .equals("canCreate", false);
    // Neither modal opens for them.
    app.halogen()
        .tenant(&forge)
        .create::<TagResource>()
        .acting_as_past_challenge(&author)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .edit::<TagResource>(rust.id)
        .acting_as_past_challenge(&author)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .index::<TagResource>()
        .acting_as_past_challenge(&contributor)
        .await
        .assert_forbidden();
    Ok(())
}

/// The modals that create and edit a tag have no header, so the tags offer no actions there: a simple
/// resource's `create_header_actions` and `edit_header_actions` don't compile, and its edit page's
/// default View and Delete aren't offered.
#[laravel::test]
async fn the_modals_have_no_header_actions(_app: Application) -> laravel::Result<()> {
    let headers = TagResource::default().schema().page_headers();
    assert!(headers.create.is_empty(), "{:?}", headers.create);
    assert!(headers.edit.is_empty(), "{:?}", headers.edit);
    Ok(())
}
