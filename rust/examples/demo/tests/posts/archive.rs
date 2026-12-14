//! The archive: the posts published more than 90 days ago, which the staff panel lists again on a
//! shelf of their own at `/admin/forge/archived-posts`, beside every post, with its own item, title
//! and subheading, the writers' scope, and no create, since a post starts on the whole shelf.

use app::admin::resources::PostResource;
use app::models::{Post, Role, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde_json::Value;

use crate::support::{ActingAsStaff, forge, staff};

const ARCHIVE: &str = "/admin/forge/archived-posts";

#[laravel::test]
async fn the_archive_lists_the_posts_published_more_than_90_days_ago(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let long_ago = Timestamp::now() - (120 * 24).hours();
    let archived =
        create!(Post::factory().published() { user: &editor, title: "Rust 2023 in review", published_at: long_ago })
            .recycle(&forge)
            .await?;
    let recent = create!(Post::factory().published() { user: &editor, title: "Rust 2026 in review" })
        .recycle(&forge)
        .await?;
    let draft = create!(Post::factory() { user: &editor, title: "Rust 2027 in preview" })
        .recycle(&forge)
        .await?;

    let page = app.get(ARCHIVE).acting_as_staff(&editor).await.assert_halogen();
    page.assert_can_see_table_records([archived.id])
        .assert_can_not_see_table_records([recent.id, draft.id])
        .equals("resource.pluralModelLabel", "Archived posts")
        .equals(
            "heading.subheading",
            "Posts published more than 90 days ago, for corrections and search updates.",
        )
        .equals("canCreate", false);
    // The whole shelf keeps every post, under its own subheading.
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_can_see_table_records([archived.id, recent.id, draft.id])
        .equals(
            "heading.subheading",
            "Every post of the title, from pitch to publication.",
        )
        .equals("canCreate", true);

    // The archived post opens under the archive's path, its View tab with it, and a recent one is out
    // of its reach.
    app.get(format!("{ARCHIVE}/{}/edit", archived.id))
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("record.title", "Rust 2023 in review")
        .equals(
            "subNavigation.0.url",
            format!("http://localhost{ARCHIVE}/{}", archived.id),
        );
    app.get(format!("{ARCHIVE}/{}/edit", recent.id))
        .acting_as_staff(&editor)
        .await
        .assert_not_found();
    // No post starts in the archive.
    app.get(format!("{ARCHIVE}/create"))
        .acting_as_staff(&editor)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_writer_finds_only_their_own_posts_in_the_archive(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let bob = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let long_ago = Timestamp::now() - (120 * 24).hours();
    let anns = create!(Post::factory().published() { user: &ann, published_at: long_ago })
        .recycle(&forge)
        .await?;
    let bobs = create!(Post::factory().published() { user: &bob, published_at: long_ago })
        .recycle(&forge)
        .await?;

    app.get(ARCHIVE)
        .acting_as_staff(&ann)
        .await
        .assert_halogen()
        .assert_can_see_table_records([anns.id])
        .assert_can_not_see_table_records([bobs.id]);
    Ok(())
}

#[laravel::test]
async fn the_archive_has_its_own_item_and_the_search_finds_a_post_once(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let long_ago = Timestamp::now() - (120 * 24).hours();
    create!(Post::factory().published() { user: &editor, title: "Borrow checker field notes", published_at: long_ago })
        .recycle(&forge)
        .await?;

    let page = app.get(ARCHIVE).acting_as_staff(&editor).await.assert_halogen();
    let navigation = page
        .prop("panel.navigation")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let newsroom = navigation
        .iter()
        .find(|group| group["label"] == "Newsroom")
        .expect("the Newsroom group");
    let archive = newsroom["items"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|item| item["label"] == "Archived posts")
        .expect("the archive's item");
    assert_eq!(archive["url"], "/admin/forge/archived-posts");

    // The search finds the post once, under the posts.
    let search = app
        .halogen::<User>()
        .tenant(&forge)
        .global_search("Borrow checker")
        .acting_as_staff(&editor)
        .await
        .assert_global_search();
    assert_eq!(search.resources(), ["posts"]);
    assert_eq!(search.groups()[0].results.len(), 1);
    Ok(())
}
