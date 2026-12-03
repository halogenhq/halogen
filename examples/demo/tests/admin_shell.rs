//! The panel's shell (P23): the theme that the first page paints, the toast of an expired page, and
//! the user menu.

use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

/// The `class` of the page's `<html>` element.
fn html_class(response: &TestResponse) -> String {
    let html = response.text();
    let tag = &html[html.find("<html").expect("an <html> tag")..];
    let class = &tag[tag.find("class=\"").expect("a class") + 7..];
    class[..class.find('"').expect("a closing quote")].to_owned()
}

#[laravel::test]
async fn the_first_page_paints_the_chosen_theme_without_a_script(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let dark = app.get("/admin").acting_as(&user).cookie("appearance", "dark").await;
    dark.assert_ok()
        .assert_header_contains("accept-ch", "sec-ch-prefers-color-scheme")
        .assert_header_contains("vary", "sec-ch-prefers-color-scheme");
    assert_eq!(html_class(&dark), "h-full dark");
    // The page's scripts are the bundle, Inertia's page data and the asset modules' import map, which don't run.
    let html = dark.text();
    let scripts: Vec<&str> = html
        .split("<script")
        .skip(1)
        .map(|tag| &tag[..tag.find('>').unwrap()])
        .collect();
    assert!(
        scripts.iter().all(|tag| [
            "type=\"module\" src=",
            "type=\"application/json\"",
            "type=\"importmap\""
        ]
        .iter()
        .any(|kind| tag.contains(kind))),
        "the theme needs no inline script: {scripts:?}"
    );

    // The browser's own preference, through its client hint, unless the user chose a theme.
    let system = |request: laravel::testing::TestRequest| {
        request
            .acting_as(&user)
            .header("sec-ch-prefers-color-scheme", "\"dark\"")
    };
    assert_eq!(html_class(&system(app.get("/admin")).await), "h-full dark");
    assert_eq!(
        html_class(&system(app.get("/admin")).cookie("appearance", "system").await),
        "h-full dark"
    );
    assert_eq!(
        html_class(&system(app.get("/admin")).cookie("appearance", "light").await),
        "h-full"
    );
    assert_eq!(html_class(&app.get("/admin").acting_as(&user).await), "h-full");

    // The login page, outside the panel's authenticated routes, paints it too.
    assert_eq!(
        html_class(&app.get("/admin/login").cookie("appearance", "dark").await),
        "h-full dark"
    );
    Ok(())
}

#[laravel::test]
async fn an_expired_page_goes_back_with_a_toast_and_saves_nothing(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = create!(Post::factory() { user: &user, title: "Kept" }).await?;
    let edit = format!("/admin/posts/{}/edit", post.id);
    let version = app
        .get("/admin")
        .acting_as(&user)
        .await
        .assert_inertia()
        .page()
        .version
        .clone();

    // A request that the CSRF check refuses, as one whose session expired is.
    let response = app
        .halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Changed"))
        .acting_as(&user)
        .from(&edit)
        .header("sec-fetch-site", "cross-site")
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .await;
    response.assert_status(303).assert_redirect_back();
    assert_eq!(Post::find_or_fail(post.id).await?.title, "Kept");

    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Changed"))
        .acting_as(&user)
        .from(&edit)
        .header("sec-fetch-site", "cross-site")
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .assert_notified(Status::Danger, "The page expired, so nothing was saved. Try again.");

    // Outside an Inertia visit, the refusal stays the framework's `419`.
    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Changed"))
        .acting_as(&user)
        .from(&edit)
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_status(419);
    assert_eq!(Post::find_or_fail(post.id).await?.title, "Kept");
    Ok(())
}

#[laravel::test]
async fn the_user_menu_shows_the_items_the_user_may_see(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { name: "Ada", email: "ada@admin.test" }).await?;
    let author = create!(User::factory() { name: "Ann", email: "ann@author.test" }).await?;

    let page = app.get("/admin").acting_as(&admin).await.assert_halogen();
    page.equals(
        "panel.userMenuItems",
        json!([
            { "label": "Profile", "url": "/admin/profile", "icon": "circle-user" },
            { "label": "Documentation", "url": "https://laravel.com/rust", "icon": "book-open" },
        ]),
    )
    .equals("panel.unsavedChangesAlerts", true)
    .equals("auth.user.name", "Ada (admin)")
    .equals("auth.user.avatarUrl", "/avatars/admin.svg");

    app.get("/admin")
        .acting_as(&author)
        .await
        .assert_halogen()
        .has_count("panel.userMenuItems", 1)
        .equals("auth.user.name", "Ann")
        .equals("auth.user.avatarUrl", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn the_panels_middleware_runs_on_its_routes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_header("cache-control", "private, no-cache");
    app.get("/admin")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_header("cache-control", "private, no-store");
    Ok(())
}
