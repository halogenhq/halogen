//! What the Headline notice plugin adds to the panel through its extension points: its stylesheet, linked after the
//! panel's own, and the banner under the heading of a post's edit page alone, which lists that post's own old links.

use app::admin::resources::PostResource;
use app::models::{Post, Role};
use halogen::testing::prelude::*;
use laravel::Application;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{forge, staff};

// A post's edit page shows the plugin's banner, so it loads the plugin's module and its stylesheet.
#[laravel::test]
async fn the_plugins_stylesheet_follows_the_panels(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    let page = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
        .await;
    let html = page.text();
    let theme = html
        .find("theme.css?id=")
        .or_else(|| html.find("app.css?id="))
        .expect("the panel's stylesheet");
    let plugin = html
        .find(r#"<link rel="stylesheet" href="http://localhost/vendor/headline-notice/headline-notice.css?id="#)
        .expect("the plugin's stylesheet");
    assert!(
        theme < plugin,
        "the plugin's rules win over the panel's at equal specificity"
    );
    app.get("/vendor/headline-notice/headline-notice.css").await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn the_banner_on_a_posts_edit_page_lists_that_posts_own_old_links(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let renamed = create!(Post::factory() { user: &author, title: "Rust in 2026" })
        .recycle(&forge)
        .await?;
    let other = create!(Post::factory() { user: &author, title: "Go in 2026" })
        .recycle(&forge)
        .await?;
    for (post, title) in [(&renamed, "Rust in 2027"), (&other, "Go in 2027")] {
        app.halogen()
            .tenant(&forge)
            .update::<PostResource>(post.id, FormData::new().set(Post::title, title))
            .acting_as_past_challenge(&author)
            .await;
    }

    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(renamed.id)
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen();
    let props = edit
        .assert_render_hook_props(
            "HeadlineNotice",
            include_str!("../../plugins/headline-notice/resources/js/halogen/headline-notice.schema.json"),
        )
        .await;
    assert_eq!(
        props,
        json!({
            "postPath": "/read/",
            "oldLinks": ["/read/forge/rust-in-2026"],
            "kept": "Renamed posts keep their old :path links.",
            "oldLinksLead": "This post's old links lead here: :links.",
        })
    );

    // The banner renders on the pages of posts alone, so the dashboard computes no props for it.
    app.get("/admin/forge")
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .equals("pageHookProps", json!({}));
    Ok(())
}
