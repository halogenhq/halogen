//! What the Redirects plugin adds to the panel through its extension points: its stylesheet, linked
//! after the panel's own; its download of the redirects that lead nowhere, a route behind the panel's
//! login and its policy; the editors' notice of how many there are, whose props each visit computes;
//! and the banner under the heading of a post's edit page alone, which lists that post's own old
//! links.

use app::admin::resources::PostResource;
use app::models::{Post, Role};
use halogen::testing::prelude::*;
use halogen_redirects::{Redirect, RedirectStatus};
use laravel::Application;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{forge, staff};

/// An editor's redirect to a post that the newsroom deleted since, which leads nowhere.
async fn broken_redirect() -> laravel::Result<Redirect> {
    create!(Redirect {
        post_id: None,
        from_path: "/read/forge/rust-weekly",
        to_path: "/read/forge/rust-in-2027",
        status: RedirectStatus::MovedPermanently,
    })
    .await
}

// The editors' sidebar shows the broken links notice, so their pages load the plugin's module and its stylesheet.
#[laravel::test]
async fn the_plugins_stylesheet_follows_the_panels(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let page = app.get("/admin/forge").acting_as_past_challenge(&editor).await;
    let html = page.text();
    let theme = html
        .find("theme.css?id=")
        .or_else(|| html.find("app.css?id="))
        .expect("the panel's stylesheet");
    let plugin = html
        .find(r#"<link rel="stylesheet" href="http://localhost/vendor/redirects/redirects.css?id="#)
        .expect("the plugin's stylesheet");
    assert!(
        theme < plugin,
        "the plugin's rules win over the panel's at equal specificity"
    );
    app.get("/vendor/redirects/redirects.css").await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn the_broken_links_download_is_the_editors(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    broken_redirect().await?;
    let post = create!(Post::factory() { title: "Live" }).recycle(&forge).await?;
    create!(Redirect {
        post_id: Some(post.id),
        from_path: "/read/forge/alive",
        to_path: format!("/read/forge/{}", post.slug),
        status: RedirectStatus::MovedPermanently,
    })
    .await?;

    app.get("/admin/redirects/broken-links")
        .await
        .assert_redirect_to("/admin/login");
    let author = staff(Role::Author).await?;
    app.get("/admin/redirects/broken-links")
        .acting_as_past_challenge(&author)
        .await
        .assert_forbidden();
    let editor = staff(Role::Editor).await?;
    let download = app
        .get("/admin/redirects/broken-links")
        .acting_as_past_challenge(&editor)
        .await;
    download.assert_ok();
    assert_eq!(download.header("content-type"), Some("text/csv; charset=utf-8"));
    assert_eq!(
        download.text(),
        "from_path,to_path\n/read/forge/rust-weekly,/read/forge/rust-in-2027\n"
    );
    Ok(())
}

#[laravel::test]
async fn the_editors_notice_counts_the_redirects_that_lead_nowhere(app: Application) -> laravel::Result<()> {
    broken_redirect().await?;
    let editor = staff(Role::Editor).await?;
    let page = app
        .get("/admin/forge")
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    let hooks = page.prop("panel.renderHooks").cloned().unwrap_or_default();
    let notice = hooks
        .as_array()
        .into_iter()
        .flatten()
        .find(|hook| hook["component"] == "BrokenLinksNotice")
        .expect("an editor gets the notice");
    assert_eq!(notice["hook"], "sidebarNavEnd");
    assert_eq!(notice["props"], json!(null), "each visit computes its props");
    page.missing("renderHookProps");
    let props = page
        .assert_render_hook_props(
            "BrokenLinksNotice",
            include_str!("../../plugins/redirects/resources/js/halogen/broken-links-notice.schema.json"),
        )
        .await;
    assert_eq!(
        props,
        json!({
            "count": 1,
            "url": "http://localhost/admin/redirects/broken-links",
            "lead": "1 redirect leads nowhere",
            "download": "Download the list",
        })
    );

    // A writer keeps no links, so neither the notice nor its props are theirs.
    let author = staff(Role::Author).await?;
    let page = app
        .get("/admin/forge")
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen();
    page.satisfies("panel.renderHooks", |hooks: Vec<serde_json::Value>| {
        hooks.iter().all(|hook| hook["component"] != "BrokenLinksNotice")
    });
    page.reload_only(&["renderHookProps"])
        .await
        .equals("renderHookProps", json!({}));
    Ok(())
}

#[laravel::test]
async fn the_redirects_banner_on_a_posts_edit_page_lists_that_posts_own_old_links(
    app: Application,
) -> laravel::Result<()> {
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
            "RedirectsNotice",
            include_str!("../../plugins/redirects/resources/js/halogen/redirects-notice.schema.json"),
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
        .reload_only(&["renderHookProps"])
        .await
        .equals("renderHookProps", json!({}));
    Ok(())
}
