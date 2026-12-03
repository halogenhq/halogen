//! Tags: a handle is a lowercase hashtag without dashes, which the list shows ready to copy beside
//! its posts count. The editors curate them; writers only tag their posts.

use app::admin::resources::TagResource;
use app::models::{Role, Tag};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::staff;

fn tag(name: &str, handle: &str) -> FormData<Tag> {
    FormData::new().set(Tag::name, name).set(Tag::handle, handle)
}

#[laravel::test]
async fn a_handle_is_a_lowercase_hashtag(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    create!(Tag::factory() { name: "Rust", handle: "rust" }).await?;

    let create = app.halogen().create::<TagResource>().acting_as(&editor).await;
    let page = create.assert_halogen();
    let handle = page.form_field("handle");
    assert_eq!(handle["deriveFrom"], json!({ "field": "name", "using": "lowercase" }));
    assert_eq!(handle["prefix"], "#");

    for (name, handle, field) in [
        ("Web Assembly", "web-assembly", "handle"),
        ("Rust lang", "rust", "handle"),
        ("Rust", "rustlang", "name"),
    ] {
        app.halogen()
            .store::<TagResource>(tag(name, handle))
            .acting_as(&editor)
            .header("accept", "application/json")
            .await
            .assert_unprocessable()
            .assert_invalid(&[field]);
    }
    app.halogen()
        .store::<TagResource>(tag("WebAssembly", "webassembly"))
        .acting_as(&editor)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("tags", json!({ "name": "WebAssembly", "handle": "webassembly" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn the_list_shows_hashtags_to_copy_and_counts_posts(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let rust = create!(Tag::factory() { name: "Rust", handle: "rust" }).await?;

    let index = app.halogen().index::<TagResource>().acting_as(&editor).await;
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
    let author = staff(Role::Author).await?;
    let contributor = staff(Role::Contributor).await?;

    app.halogen()
        .index::<TagResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("canCreate", false);
    app.halogen()
        .create::<TagResource>()
        .acting_as(&author)
        .await
        .assert_forbidden();
    app.halogen()
        .index::<TagResource>()
        .acting_as(&contributor)
        .await
        .assert_forbidden();
    Ok(())
}
