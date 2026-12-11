//! What the Redirects plugin adds to the panel through its extension points: its stylesheet, linked
//! after the panel's own; its download of the redirects that lead nowhere, a route behind the panel's
//! login and its policy; the editors' notice of how many there are, whose props each visit computes;
//! the banner under the heading of a post's edit page alone; and its boot, which refuses a post path
//! that ends nowhere.

use app::admin::panel;
use app::admin::plugins::Redirects;
use app::admin::plugins::redirects::RedirectsConfig;
use app::models::{Post, Redirect, RedirectStatus, Role, User};
use halogen::testing::prelude::*;
use halogen::{AnyPanel, Plugin};
use laravel::Application;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::staff;
use crate::support::{ActingAsStaff, forge};

/// An editor's redirect to a post that the newsroom deleted since, which leads nowhere.
async fn broken_redirect() -> laravel::Result<Redirect> {
    create!(Redirect {
        post_id: None,
        from_path: "/posts/rust-weekly",
        to_path: "/posts/rust-in-2027",
        status: RedirectStatus::MovedPermanently,
    })
    .await
}

#[laravel::test]
async fn the_plugins_stylesheet_follows_the_panels(app: Application) -> laravel::Result<()> {
    let author = staff(Role::Author).await?;
    let page = app.get("/admin/forge").acting_as_staff(&author).await;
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
        from_path: "/posts/alive",
        to_path: format!("/posts/{}", post.slug),
        status: RedirectStatus::MovedPermanently,
    })
    .await?;

    app.get("/admin/redirects/broken-links")
        .await
        .assert_redirect_to("/admin/login");
    let author = staff(Role::Author).await?;
    app.get("/admin/redirects/broken-links")
        .acting_as_staff(&author)
        .await
        .assert_forbidden();
    let editor = staff(Role::Editor).await?;
    let download = app.get("/admin/redirects/broken-links").acting_as_staff(&editor).await;
    download.assert_ok();
    assert_eq!(download.header("content-type"), Some("text/csv; charset=utf-8"));
    assert_eq!(
        download.text(),
        "from_path,to_path\n/posts/rust-weekly,/posts/rust-in-2027\n"
    );
    Ok(())
}

#[laravel::test]
async fn the_editors_notice_counts_the_redirects_that_lead_nowhere(app: Application) -> laravel::Result<()> {
    broken_redirect().await?;
    let editor = staff(Role::Editor).await?;
    let page = app.get("/admin/forge").acting_as_staff(&editor).await.assert_halogen();
    let hooks = page.prop("panel.renderHooks").cloned().unwrap_or_default();
    let notice = hooks
        .as_array()
        .into_iter()
        .flatten()
        .find(|hook| hook["component"] == "BrokenLinksNotice")
        .expect("an editor gets the notice");
    assert_eq!(notice["hook"], "sidebarNavEnd");
    assert_eq!(notice["props"], json!(null), "each visit computes its props");
    let key = notice["propsKey"].as_str().expect("its props' key").to_owned();
    page.missing("renderHookProps");
    page.reload_only(&["renderHookProps"]).await.equals(
        &format!("renderHookProps.{key}"),
        json!({ "count": 1, "url": "http://localhost/admin/redirects/broken-links" }),
    );

    // A writer keeps no links, so neither the notice nor its props are theirs.
    let author = staff(Role::Author).await?;
    let page = app.get("/admin/forge").acting_as_staff(&author).await.assert_halogen();
    page.satisfies("panel.renderHooks", |hooks: Vec<serde_json::Value>| {
        hooks.iter().all(|hook| hook["component"] != "BrokenLinksNotice")
    });
    page.reload_only(&["renderHookProps"])
        .await
        .equals("renderHookProps", json!({}));
    Ok(())
}

#[laravel::test]
async fn a_post_path_that_ends_nowhere_stops_the_boot() {
    let config = RedirectsConfig {
        post_path: "/posts".into(),
        search_console_property: String::new(),
    };
    let panel = panel();
    let panel: &AnyPanel<User> = &panel;
    let error = Redirects::default()
        .boot(panel, &config)
        .await
        .expect_err("the boot refuses it");
    assert!(error.to_string().contains("REDIRECTS_POST_PATH `/posts`"), "{error}");
    Redirects::default()
        .boot(
            panel,
            &RedirectsConfig {
                post_path: "/posts/".into(),
                ..config
            },
        )
        .await
        .expect("a path that ends before the slug boots");
}
