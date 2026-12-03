//! The panel's shell (P23): the theme that the first page paints, the toast of an expired page, the
//! user menu and the panel's middleware.

use app::admin::resources::CategoryResource;
use app::models::{Category, Role, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use crate::support::staff;

/// The `class` of the page's `<html>` element.
fn html_class(response: &TestResponse) -> String {
    let html = response.text();
    let tag = &html[html.find("<html").expect("an <html> tag")..];
    let class = &tag[tag.find("class=\"").expect("a class") + 7..];
    class[..class.find('"').expect("a closing quote")].to_owned()
}

#[laravel::test]
async fn the_first_page_paints_the_chosen_theme_without_a_script(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    let dark = app.get("/admin").acting_as(&editor).cookie("appearance", "dark").await;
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

    // The browser's own preference, through its client hint, unless the staff member chose a theme.
    let system = |request: laravel::testing::TestRequest| {
        request
            .acting_as(&editor)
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
    assert_eq!(html_class(&app.get("/admin").acting_as(&editor).await), "h-full");

    // The login page, outside the panel's authenticated routes, paints it too.
    assert_eq!(
        html_class(&app.get("/admin/login").cookie("appearance", "dark").await),
        "h-full dark"
    );
    Ok(())
}

#[laravel::test]
async fn an_expired_page_goes_back_with_a_toast_and_saves_nothing(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    create!(Category::factory() { name: "Kept", slug: "kept" }).await?;
    let edit = app.halogen().edit_url::<CategoryResource>("kept");
    let version = app
        .get("/admin")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .page()
        .version
        .clone();
    let rename = || {
        app.halogen()
            .update::<CategoryResource>(
                "kept",
                FormData::new()
                    .set(Category::name, "Changed")
                    .set(Category::slug, "kept"),
            )
            .acting_as(&editor)
            .from(&edit)
            .header("sec-fetch-site", "cross-site")
    };

    // A request that the CSRF check refuses, as one whose session expired is.
    let inertia = || {
        rename()
            .header("x-inertia", "true")
            .header("x-inertia-version", &version)
    };
    inertia().await.assert_status(303).assert_redirect_back();
    inertia()
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .assert_notified(Status::Danger, "The page expired, so nothing was saved. Try again.");

    // Outside an Inertia visit, the refusal stays the framework's `419`.
    rename().await.assert_status(419);
    let kept = Category::first_where(Category::slug.eq("kept")).await?.expect("kept");
    assert_eq!(kept.name, "Kept");
    Ok(())
}

#[laravel::test]
async fn the_user_menu_shows_the_items_the_member_may_see(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory().admin() { name: "Linh Tran", avatar: "avatars/linh-tran.png" }).await?;
    let author = create!(User::factory().author() { name: "An Pham" }).await?;
    let profile = json!({ "label": "Profile", "url": "/admin/profile", "icon": "circle-user" });

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("panel.userMenuItems", json!([profile]))
        .equals("panel.unsavedChangesAlerts", true)
        .equals("auth.user.name", "Linh Tran (Admin)")
        .equals("auth.user.avatarUrl", "/storage/avatars/linh-tran.png");

    // Writers follow the house style.
    app.get("/admin")
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals(
            "panel.userMenuItems",
            json!([
                profile,
                { "label": "Style guide", "url": "https://theforge.example/style-guide", "icon": "book-open" },
            ]),
        )
        .equals("auth.user.name", "An Pham (Author)")
        .equals("auth.user.avatarUrl", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn the_panels_middleware_runs_on_its_routes(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_header("cache-control", "private, no-cache");
    app.get("/admin")
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_header("cache-control", "private, no-store");
    Ok(())
}
