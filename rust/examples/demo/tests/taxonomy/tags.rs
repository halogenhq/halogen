//! Tags: a simple resource, whose list creates and edits them in its modal, with no create or edit
//! page, under the version check. A handle is a lowercase hashtag without dashes, which the list
//! shows ready to copy beside its posts count. The editors curate them; writers only tag their posts.

use app::admin::resources::TagResource;
use app::models::{Role, Tag};
use halogen::testing::prelude::*;
use halogen::{Resource, Status};
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::staff;
use crate::support::{ActingAsStaff, forge};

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
        .acting_as_staff(&editor)
        .await
        .assert_not_found();
    app.get(format!("/admin/forge/tags/{}/edit", rust.id))
        .acting_as_staff(&editor)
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
        .acting_as_staff(&editor)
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
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .has("recordModal")
        .missing("recordModal.record");
    app.halogen()
        .tenant(&forge)
        .edit::<TagResource>(rust.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("recordModal.record.name", "Rust")
        .equals("recordModal.record.handle", "rust")
        .has("recordModal.record.version");

    // A save goes back to the list, which reloads its records.
    app.halogen()
        .tenant(&forge)
        .store::<TagResource>(tag("WebAssembly", "webassembly"))
        .acting_as_staff(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    app.halogen()
        .tenant(&forge)
        .update::<TagResource>(rust.id, tag("Rust", "rustlang"))
        .acting_as_staff(&editor)
        .from(LIST)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notified(Status::Success, "Tag saved");
    app.assert_database_has("tags", json!({ "name": "WebAssembly", "handle": "webassembly" }))
        .await;
    app.assert_database_has("tags", json!({ "id": rust.id, "handle": "rustlang" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn a_save_from_the_modal_that_another_overtook_writes_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let rust = create!(Tag::factory() { name: "Rust", handle: "rust" })
        .recycle(&forge)
        .await?;
    let opened = app
        .halogen()
        .tenant(&forge)
        .edit::<TagResource>(rust.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .prop("recordModal.record.version")
        .cloned()
        .expect("the modal's record has a version");

    app.halogen()
        .tenant(&forge)
        .update::<TagResource>(rust.id, tag("Rust lang", "rust").version(opened.clone()))
        .acting_as_staff(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    app.halogen()
        .tenant(&forge)
        .update::<TagResource>(rust.id, tag("Rustacean", "rust").version(opened))
        .acting_as_staff(&editor)
        .from(LIST)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .flash("conflict.theirs.name", "Rust lang")
        .missing_flash("toasts");
    assert_eq!(Tag::find_or_fail(rust.id).await?.name, "Rust lang");
    Ok(())
}

#[laravel::test]
async fn a_handle_is_a_lowercase_hashtag(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    create!(Tag::factory() { name: "Rust", handle: "rust" })
        .recycle(&forge)
        .await?;

    let list = app
        .halogen()
        .tenant(&forge)
        .index::<TagResource>()
        .acting_as_staff(&editor)
        .await;
    let page = list.assert_halogen();
    let handle = page.form_field("handle");
    assert_eq!(handle["deriveFrom"], json!({ "field": "name", "using": "lowercase" }));
    assert_eq!(handle["prefix"], "#");

    for (name, handle, field) in [
        ("Web Assembly", "web-assembly", "handle"),
        ("Rust lang", "rust", "handle"),
        ("Rust", "rustlang", "name"),
    ] {
        app.halogen()
            .tenant(&forge)
            .store::<TagResource>(tag(name, handle))
            .acting_as_staff(&editor)
            .header("accept", "application/json")
            .await
            .assert_unprocessable()
            .assert_invalid(&[field]);
    }
    Ok(())
}

#[laravel::test]
async fn the_list_shows_hashtags_to_copy_and_counts_posts(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let rust = create!(Tag::factory() { name: "Rust", handle: "rust" })
        .recycle(&forge)
        .await?;

    let index = app
        .halogen()
        .tenant(&forge)
        .index::<TagResource>()
        .acting_as_staff(&editor)
        .await;
    index
        .assert_halogen()
        .equals("resource.table.columns.1.name", "handle")
        .equals("resource.table.columns.1.prefix", "#")
        .equals("resource.table.columns.1.copyable", true)
        .equals("resource.table.columns.2.name", "posts_count")
        .equals("records.data.0.id", rust.id)
        .equals("records.data.0.posts_count", 0);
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
        .acting_as_staff(&author)
        .await
        .assert_halogen()
        .equals("canCreate", false);
    // Neither modal opens for them.
    app.halogen()
        .tenant(&forge)
        .create::<TagResource>()
        .acting_as_staff(&author)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .edit::<TagResource>(rust.id)
        .acting_as_staff(&author)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .index::<TagResource>()
        .acting_as_staff(&contributor)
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
