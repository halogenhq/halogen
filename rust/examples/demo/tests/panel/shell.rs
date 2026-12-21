//! The panel's shell (P23): the theme that the first page paints and the chunks it preloads (T42.6),
//! a policy's refusal that no expired page's toast hides, the user menu, the panel's middleware and its Content Security
//! Policy; and The Forge's own look (T44.5): the theme that Tailwind compiles from Halogen's
//! stylesheet and the asset module's components, which the panel loads in place of its own
//! stylesheet at the theme's content hash, and the anvil of the logo on the dashboard's navigation
//! item, from lucide's set like the panel's other icons (U15).

use app::admin::actions::{ChangeAuthor, ChangeAuthorInput, Publish, PublishInput};
use app::admin::resources::{CategoryResource, PostResource};
use app::models::{Category, Post, Role, User};
use halogen::testing::prelude::*;
use halogen::{Renderer, Status};
use halogen_react::React;
use laravel::model::create;
use laravel::task;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::dev_mcp::in_production;
use crate::support::{draft, forge, script_nonce, staff};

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

    let dark = app
        .get("/admin/forge")
        .acting_as_past_challenge(&editor)
        .cookie("appearance", "dark")
        .await;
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
            .acting_as_past_challenge(&editor)
            .header("sec-ch-prefers-color-scheme", "\"dark\"")
    };
    assert_eq!(html_class(&system(app.get("/admin/forge")).await), "h-full dark");
    assert_eq!(
        html_class(&system(app.get("/admin/forge")).cookie("appearance", "system").await),
        "h-full dark"
    );
    assert_eq!(
        html_class(&system(app.get("/admin/forge")).cookie("appearance", "light").await),
        "h-full"
    );
    assert_eq!(
        html_class(&app.get("/admin/forge").acting_as_past_challenge(&editor).await),
        "h-full"
    );

    // The login page, outside the panel's authenticated routes, paints it too.
    assert_eq!(
        html_class(&app.get("/admin/login").cookie("appearance", "dark").await),
        "h-full dark"
    );
    Ok(())
}

#[laravel::test]
async fn a_policys_refusal_is_no_expired_page(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    create!(Category::factory() { name: "Kept", slug: "kept" })
        .recycle(&forge)
        .await?;
    let edit = app.halogen().tenant(&forge).edit_url::<CategoryResource>("kept");
    let version = app
        .get("/admin/forge")
        .acting_as_past_challenge(&author)
        .await
        .assert_inertia()
        .page()
        .version
        .clone();

    // An author's rename goes back with the policy's own message, never the expired page's toast that
    // `authentication/csrf-token-mismatch` shows.
    let denied = app
        .halogen()
        .tenant(&forge)
        .update::<CategoryResource>(
            "kept",
            FormData::new()
                .set(Category::name, "Changed")
                .set(Category::slug, "kept"),
        )
        .acting_as_past_challenge(&author)
        .from(&edit)
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .await;
    denied.assert_status(303).assert_header_missing("x-csrf-error");
    app.halogen()
        .tenant(&forge)
        .index::<CategoryResource>()
        .acting_as_past_challenge(&author)
        .with_cookies_from(&denied)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The editors keep the sections.");
    let kept = Category::first_where(Category::slug.eq("kept")).await?.expect("kept");
    assert_eq!(kept.name, "Kept");
    Ok(())
}

#[laravel::test]
async fn the_user_menu_shows_the_items_the_member_may_see(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = create!(User::factory().has(User::publications, &forge).admin() { name: "Linh Tran", avatar: "avatars/linh-tran.png" }).await?;
    let author = create!(User::factory().has(User::publications, &forge).author() { name: "An Pham" }).await?;
    let profile = json!({ "label": "Profile", "url": "/admin/forge/profile", "icon": "circle-user" });

    app.get("/admin/forge")
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .equals("panel.userMenu.groups", json!([[profile]]))
        .equals("panel.unsavedChangesAlerts", true)
        .equals("auth.user.name", "Linh Tran (Admin)")
        .equals("auth.user.avatarUrl", "/storage/avatars/linh-tran.png");

    // Writers follow the house style, reach the contributors' portal, and start their pitches over in a group of its
    // own.
    let page = app.get("/admin/forge").acting_as_past_challenge(&author).await;
    let page = page.assert_halogen();
    page.equals(
        "panel.userMenu.groups.0",
        json!([
            profile,
            {
                "label": "Style guide",
                "url": "/style-guide",
                "openUrlInNewTab": true,
                "icon": "book-open",
            },
            { "label": "Contributor portal", "url": "/write", "icon": "pen-line" },
        ]),
    )
    .equals("panel.userMenu.groups.1.0.label", "Clear my drafts")
    .equals("panel.userMenu.groups.1.0.color", "danger")
    .equals("panel.userMenu.groups.1.0.action.name", "clear-my-drafts")
    .equals("panel.userMenu.groups.1.0.action.requiresConfirmation", true)
    .equals("auth.user.name", "An Pham (Author)")
    .equals("auth.user.avatarUrl", serde_json::Value::Null);
    app.get("/style-guide").await.assert_ok().assert_see("House style");
    Ok(())
}

#[laravel::test]
async fn the_panels_middleware_runs_on_its_routes(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_header("cache-control", "private, no-cache");
    app.get("/admin/forge")
        .acting_as_past_challenge(&editor)
        .await
        .assert_ok()
        .assert_header("cache-control", "private, no-store");
    Ok(())
}

#[laravel::test]
async fn every_page_runs_only_the_scripts_that_carry_its_nonce(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    let page = app.get("/admin/forge").acting_as_past_challenge(&editor).await;
    page.assert_ok();
    let nonce = script_nonce(&page);
    let carried = format!("nonce=\"{nonce}\"");
    // The bundle, the asset module's import map and its preload, and the tag that Vite's own
    // preloads read the nonce from, all carry it.
    let html = page.text();
    for tag in [
        "<meta property=\"csp-nonce\"",
        "<script type=\"module\"",
        "<script type=\"importmap\"",
        "<link rel=\"modulepreload\"",
        "<link rel=\"prefetch\"",
    ] {
        let start = html.find(tag).unwrap_or_else(|| panic!("{tag} in {html}"));
        let end = start + html[start..].find('>').expect("the tag's end");
        assert!(html[start..end].contains(&carried), "{tag} carries the nonce");
    }

    // Each response has its own, the login page's and a missing page's too.
    assert_ne!(script_nonce(&app.get("/admin/login").await), nonce);
    let missing = app.get("/admin/forge/missing").acting_as_past_challenge(&editor).await;
    missing.assert_not_found();
    script_nonce(&missing);
    Ok(())
}

#[laravel::test]
async fn the_first_page_preloads_its_chunks_beside_the_bundle(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let manifest = std::fs::read(format!("{}/manifest.json", React::DIST)).expect("the bundle's manifest");
    let manifest: Value = serde_json::from_slice(&manifest).expect("a Vite manifest");
    let list = manifest["src/pages/Resources/Index.tsx"]["file"]
        .as_str()
        .expect("the list page's chunk");

    let html = app
        .get("/admin/forge/posts")
        .acting_as_past_challenge(&editor)
        .await
        .assert_ok()
        .text();
    let preload = format!(r#"<link rel="modulepreload" href="http://localhost/vendor/halogen-react/{list}""#);
    let script = html.find(r#"<script type="module" src="#).expect("the bundle");
    assert!(html.find(&preload).is_some_and(|at| at < script), "{html}");
    // Vite names a chunk by its content, so it needs no `?id=` to be cached for good.
    assert!(!html.contains(&format!("{list}?id=")), "{html}");

    // The dashboard preloads its own page, and prefetches the list's.
    let dashboard = app
        .get("/admin/forge")
        .acting_as_past_challenge(&editor)
        .await
        .assert_ok()
        .text();
    assert!(!dashboard.contains(&preload), "{dashboard}");
    let prefetch =
        format!(r#"<link rel="prefetch" as="script" crossorigin href="http://localhost/vendor/halogen-react/{list}""#);
    assert!(dashboard.contains(&prefetch), "{dashboard}");
    assert!(!html.contains(&prefetch), "{html}");
    Ok(())
}

#[laravel::test]
async fn a_members_error_page_keeps_the_shell_and_a_guests_offers_the_login(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let author = staff(Role::Author).await?;
    let post = draft(&author, "Not for viewers").await?;

    // A viewer reads posts but edits none: the edit page is the policy's 403, which the panel's layout
    // shows with the sidebar that the member's navigation fills.
    let denied = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_past_challenge(&viewer)
        .await;
    denied.assert_forbidden();
    denied
        .assert_halogen()
        .component("Halogen/Error")
        .equals("error.status", 403)
        .has("panel.navigation.0.items")
        .missing("panel.loginUrl");

    // A record key that doesn't exist is the same page's 404.
    let missing = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(424_242)
        .acting_as_past_challenge(&viewer)
        .await;
    missing.assert_not_found();
    missing
        .assert_halogen()
        .component("Halogen/Error")
        .equals("error.status", 404)
        .has("panel.navigation.0.items");

    // A guest has no navigation, and their pages carry where to log in.
    app.get("/admin/login")
        .await
        .assert_halogen()
        .equals("panel.navigation", json!([]))
        .has("panel.loginUrl");
    Ok(())
}

#[laravel::test]
async fn the_panel_words_the_toast_of_a_body_too_large(app: Application) -> laravel::Result<()> {
    let author = staff(Role::Author).await?;
    app.get("/admin/forge")
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .equals(
            "panel.errorNotifications.413",
            json!({
                "title": "Too large to save",
                "body": "Images must be under 16 MB: export a smaller one and try again.",
            }),
        )
        .missing("panel.withoutErrorNotifications")
        .missing("panel.withoutBreadcrumbs");
    Ok(())
}

#[laravel::test]
async fn a_writer_clears_their_drafts_from_the_user_menu(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let colleague = staff(Role::Author).await?;
    let mine = [draft(&author, "Pitch one").await?, draft(&author, "Pitch two").await?];
    let published = create!(Post::factory().published() { user: &author, title: "Out" })
        .recycle(&forge)
        .await?;
    let theirs = draft(&colleague, "Their pitch").await?;

    let cleared = app
        .post("/admin/forge/user-menu/actions/clear-my-drafts")
        .json(json!({}))
        .acting_as_past_challenge(&author)
        .submitted_from("/admin/forge")
        .await;
    cleared.assert_redirect_to("/admin/forge");
    app.get("/admin/forge")
        .acting_as_past_challenge(&author)
        .with_cookies_from(&cleared)
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted 2 drafts.");
    for draft in &mine {
        app.assert_database_missing("posts", json!({ "id": draft.id })).await;
    }
    app.assert_database_has("posts", json!({ "id": published.id })).await;
    app.assert_database_has("posts", json!({ "id": theirs.id })).await;

    // An editor keeps no drafts of their own here, so the menu doesn't offer it, and a run is denied.
    let editor = staff(Role::Editor).await?;
    app.get("/admin/forge")
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .missing("panel.userMenu.groups.1");
    app.post("/admin/forge/user-menu/actions/clear-my-drafts")
        .json(json!({}))
        .acting_as_past_challenge(&editor)
        .submitted_from("/admin/forge")
        .await
        .assert_forbidden();
    app.post("/admin/forge/user-menu/actions/nope")
        .json(json!({}))
        .acting_as_past_challenge(&author)
        .submitted_from("/admin/forge")
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_draft_an_editor_publishes_or_hands_over_meanwhile_is_never_cleared(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let colleague = staff(Role::Author).await?;
    let editor = staff(Role::Editor).await?;
    let [publishing, handing_over] = [draft(&author, "Pitch one").await?, draft(&author, "Pitch two").await?];

    let (cleared, published, handed_over) = task::join!(
        app.post("/admin/forge/user-menu/actions/clear-my-drafts")
            .json(json!({}))
            .acting_as_past_challenge(&author)
            .submitted_from("/admin/forge")
            .into_future(),
        app.halogen()
            .tenant(&forge)
            .call_action::<PostResource, Publish>(publishing.id, PublishInput { published_at: None })
            .acting_as_past_challenge(&editor)
            .into_future(),
        app.halogen()
            .tenant(&forge)
            .call_action::<PostResource, ChangeAuthor>(handing_over.id, ChangeAuthorInput { user_id: colleague.id })
            .acting_as_past_challenge(&editor)
            .into_future(),
    );
    cleared.assert_redirect_to("/admin/forge");
    // In whichever order the writes land, the clear deletes a post only while it is still the
    // author's draft: the editor's action then finds no post, or else the post stays with its change.
    match Post::find(publishing.id).await? {
        Some(post) => assert!(post.published, "the published post stays published"),
        None => {
            published.assert_not_found();
        }
    };
    match Post::find(handing_over.id).await? {
        Some(post) => assert_eq!(post.user_id, colleague.id, "the handed-over post stays the colleague's"),
        None => {
            handed_over.assert_not_found();
        }
    };
    Ok(())
}

#[laravel::test]
async fn the_panel_carries_its_icons_theme_color_and_manifest(app: Application) -> laravel::Result<()> {
    let html = app.get("/admin/login").cookie("appearance", "dark").await.text();
    assert!(
        html.contains(r#"<link rel="apple-touch-icon" href="/apple-touch-icon.png">"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<link rel="manifest" href="/admin/manifest.webmanifest">"#),
        "{html}"
    );
    assert!(
        html.contains(r##"<meta name="theme-color" content="#10110f" data-light="#fafaf9" data-dark="#10110f">"##),
        "the dark page's chrome is dark: {html}"
    );
    assert!(
        html.contains(r#"data-appearance="dark""#),
        "the bundle starts from the choice: {html}"
    );

    // The browser fetches the manifest without cookies.
    let manifest = app.get("/admin/manifest.webmanifest").await;
    manifest
        .assert_ok()
        .assert_header("content-type", "application/manifest+json");
    assert_eq!(
        manifest.json(),
        json!({
            "name": "The Forge",
            "short_name": "The Forge",
            "start_url": "/admin",
            "scope": "/admin",
            "display": "standalone",
            "icons": [{ "src": "/apple-touch-icon.png", "sizes": "180x180" }],
            "theme_color": "#fafaf9",
        })
    );
    Ok(())
}

#[laravel::test]
async fn the_system_theme_follows_the_scheme_the_bundle_found_without_a_hint(app: Application) -> laravel::Result<()> {
    // Firefox and Safari send no client hint: the bundle keeps the system's scheme for the next page.
    let page = app
        .get("/admin/login")
        .cookie("appearance", "system")
        .cookie("prefers_color_scheme", "dark")
        .await;
    assert_eq!(html_class(&page), "h-full dark");
    assert_eq!(html_class(&app.get("/admin/login").await), "h-full");
    Ok(())
}

#[laravel::test]
async fn the_widest_pages_take_the_whole_width_and_the_others_keep_the_panels(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    for (url, width) in [
        ("/admin/forge/posts", "resource.maxContentWidth"),
        ("/admin/forge/meetups/create", "resource.maxContentWidth"),
        ("/admin/forge/calendar", "maxContentWidth"),
    ] {
        let page = app
            .get(url)
            .acting_as_past_challenge(&editor)
            .await
            .assert_ok()
            .assert_halogen();
        page.equals(width, "full").missing("panel.maxContentWidth");
    }
    for (url, width) in [
        ("/admin/forge/categories", "resource.maxContentWidth"),
        ("/admin/forge/profile", "page.maxContentWidth"),
    ] {
        let page = app
            .get(url)
            .acting_as_past_challenge(&editor)
            .await
            .assert_ok()
            .assert_halogen();
        page.missing(width).missing("panel.maxContentWidth");
    }
    // The login pages keep the renderer's width, and the sidebar its breakpoint.
    app.get("/admin/login")
        .await
        .assert_halogen()
        .missing("panel.simplePageMaxContentWidth")
        .missing("panel.sidebar.breakpoint");
    Ok(())
}

#[laravel::test]
async fn the_theme_replaces_the_panels_stylesheet(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    let html = app.get("/admin/forge").acting_as_past_challenge(&editor).await.text();
    let fonts = html
        .find("/vendor/halogen-react/fonts.css?id=")
        .expect("the page loads Halogen's fonts");
    let theme = html
        .find(r#"<link rel="stylesheet" href="/build/halogen/theme.css?id="#)
        .expect("the page loads the theme at its content hash");
    assert!(fonts < theme, "{html}");
    // Both compiles' utilities on one page would let the theme's `border` beat Halogen's variants.
    assert!(
        !html.contains("/vendor/halogen-react/app.css"),
        "the theme holds Halogen's styles: {html}"
    );
    Ok(())
}

#[laravel::test]
async fn both_panels_layer_the_house_style_over_their_stylesheet(app: Application) {
    for page in ["/admin/login", "/write/register"] {
        let html = app.get(page).await.assert_ok().text();
        let stylesheet = html.find("/build/halogen/theme.css?id=").expect("the stylesheet");
        let house_style = html
            .find("/vendor/forge-theme/theme.css?id=")
            .expect("the house style at its content hash");
        assert!(stylesheet < house_style, "{page}: {html}");
    }
}

#[laravel::test]
async fn the_dashboards_navigation_item_shows_the_forges_anvil(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    app.get("/admin/forge")
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("panel.icons", json!({ "dashboardNavigationItem": "anvil" }));
    Ok(())
}

#[laravel::test(app = in_production)]
async fn the_public_deployment_says_that_it_is_the_demo(app: Application) {
    app.get("/admin/login")
        .await
        .assert_halogen()
        .equals("panel.environment", json!({ "label": "Demo", "color": "info" }));
}
