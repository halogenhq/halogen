//! The panel's routes: the login redirect, the branding, the embedded bundle and its version, and the
//! shared and once props.

use std::collections::BTreeSet;

use app::admin::resources::{CategoryResource, StaffResource};
use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{forge, staff};

#[laravel::test]
async fn guests_are_sent_to_the_admin_login(app: Application) {
    let forge = forge().await.expect("The Forge");
    app.get("/admin/forge").await.assert_redirect_to("/admin/login");
    app.halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .header("accept", "application/json")
        .await
        .assert_status(401);

    let login = app.get("/admin/login").await;
    login.assert_ok();
    login.assert_halogen().component("Halogen/Auth/Login");
    let html = login.text();
    assert!(html.contains("/vendor/halogen-react/app.js?id="), "{html}");
    assert!(
        !html.contains("resources/js/app.tsx"),
        "host Vite tags leaked into the admin root view"
    );
    assert!(
        html.contains("<title data-inertia=\"title\">The Forge</title>"),
        "{html}"
    );
    assert!(html.contains("noindex"), "{html}");
}

#[laravel::test]
async fn the_panel_shows_the_magazines_branding(app: Application) {
    let login = app.get("/admin/login").await;
    login
        .assert_halogen()
        .equals("panel.brandName", "The Forge")
        .equals("panel.brandLogo", "/logo.svg")
        .equals("panel.darkModeBrandLogo", "/logo-dark.svg")
        .equals("panel.brandLogoHeight", "2rem");
    // The staff's panel keeps Halogen's own accent.
    assert!(!login.text().contains(":root{--primary-"), "{}", login.text());
}

#[laravel::test]
async fn the_portals_accent_overrides_the_tokens_of_its_stylesheet(app: Application) {
    // Its shades follow the page's stylesheet, The Forge's theme, and carry the page's nonce.
    let html = app.get("/write/register").await.assert_ok().text();
    let (stylesheet, favicon, colors) = (
        html.find("/build/halogen/theme.css").unwrap(),
        html.find(r#"<link rel="icon" href="/favicon.ico">"#).unwrap(),
        html.find(":root{--primary-").unwrap(),
    );
    assert!(stylesheet < favicon && favicon < colors, "{html}");
    assert!(
        html[..colors].ends_with(r#"">"#) && html[..colors].rfind("<style nonce=\"") > Some(favicon),
        "{html}"
    );
    assert!(html[colors..].contains(".dark{--primary-"), "{html}");
}

#[laravel::test]
async fn the_host_pages_keep_their_own_inertia_stack(app: Application) {
    let home = app.get("/").await;
    home.assert_ok();
    let html = home.text();
    assert!(!html.contains("/vendor/halogen-react/"), "{html}");
    home.assert_inertia().missing("panel");
}

#[laravel::test]
async fn the_versioned_entry_loads_hashed_chunks(app: Application) {
    let html = app.get("/admin/login").await.text();
    let start = html
        .find("/vendor/halogen-react/app.js?id=")
        .expect("a versioned app.js");
    let entry = &html[start..start + html[start..].find('"').expect("a closing quote")];

    let facade = app.get(entry).await;
    facade
        .assert_ok()
        .assert_header_contains("content-type", "javascript")
        .assert_header_contains("cache-control", "immutable");
    let body = facade.text();
    let start = body.find("assets/app-").expect("app.js imports the hashed shell chunk");
    let chunk = &body[start..start + body[start..].find(".js").expect("a .js chunk") + 3];

    // A chunk's name holds its content hash, so it is immutable at its plain URL, in the encoding that the
    // browser prefers.
    app.get(format!("/vendor/halogen-react/{chunk}"))
        .header("accept-encoding", "gzip, deflate, br")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "javascript")
        .assert_header_contains("cache-control", "immutable")
        .assert_header("content-encoding", "br")
        .assert_header("vary", "Accept-Encoding");
}

#[laravel::test]
async fn the_panel_and_its_stylesheet_are_compressed(app: Application) {
    let login = app.get("/admin/login").header("accept-encoding", "gzip").await;
    login.assert_ok().assert_header("content-encoding", "gzip");

    let html = app.get("/admin/login").await.text();
    let start = html
        .find("/vendor/halogen-react/fonts.css?id=")
        .expect("a versioned fonts.css");
    let stylesheet = &html[start..start + html[start..].find('"').expect("a closing quote")];
    app.get(stylesheet)
        .header("accept-encoding", "br")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "css")
        .assert_header_contains("cache-control", "immutable")
        .assert_header("content-encoding", "br");
    // The stylesheet keeps its name, so only its hash makes it immutable.
    app.get("/vendor/halogen-react/fonts.css")
        .await
        .assert_ok()
        .assert_header("cache-control", "no-cache")
        .assert_header_missing("content-encoding");
    app.get("/vendor/halogen-react/assets/missing.js")
        .await
        .assert_not_found()
        .assert_header("cache-control", "no-store");
    app.get("/vendor/halogen-react/assets/..%2F..%2FCargo.toml")
        .await
        .assert_not_found();
}

#[laravel::test]
async fn the_theme_and_the_asset_module_arrive_compressed_and_stay_in_the_browser(app: Application) {
    let html = app.get("/admin/login").await.assert_ok().text();
    for (path, content_type) in [
        ("/build/halogen/theme.css", "css"),
        ("/build/halogen-extensions/extensions.js", "javascript"),
    ] {
        let versioned = format!("{path}?id=");
        let start = html
            .find(&versioned)
            .unwrap_or_else(|| panic!("no versioned {path}: {html}"));
        let url = &html[start..start + html[start..].find('"').expect("a closing quote")];
        let compressed = app.get(url).header("accept-encoding", "gzip, deflate, br, zstd").await;
        compressed
            .assert_ok()
            .assert_header_contains("content-type", content_type)
            .assert_header("content-encoding", "br")
            .assert_header("vary", "Accept-Encoding")
            .assert_header("cache-control", "public, max-age=31536000, immutable");
        app.get(url)
            .header("accept-encoding", "gzip")
            .await
            .assert_ok()
            .assert_header("content-encoding", "gzip");

        // A client that accepts neither gets the file as Vite wrote it, under the same tag.
        let plain = app.get(url).await;
        plain.assert_ok().assert_header_missing("content-encoding");
        let file = std::fs::read_to_string(format!("{}/public{path}", env!("CARGO_MANIFEST_DIR"))).expect("the file");
        assert!(plain.text() == file, "{path} isn't the file");
        assert_eq!(plain.header("etag"), compressed.header("etag"));

        // Only the content's own hash makes the URL immutable.
        for stale in [path.to_owned(), format!("{path}?id=0000000000000000")] {
            app.get(stale)
                .await
                .assert_ok()
                .assert_header("cache-control", "no-cache");
        }
    }
}

#[laravel::test]
async fn inertia_visits_use_the_panel_version(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let first = app.get("/admin/forge").acting_as_past_challenge(&admin).await;
    let version = first.assert_inertia().page().version.clone();
    // The content hashes of Halogen's bundle and of the asset modules alone, with no origin, so that
    // every host name of the magazine agrees on it.
    assert!(
        version.len() == 16 && version.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "{version}"
    );

    let visit = app
        .halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_past_challenge(&admin)
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .await;
    visit.assert_ok();
    let page = visit.assert_halogen().resource::<StaffResource>();
    page.component("Halogen/Resources/Index")
        // The Newsroom's posts, at the head of the first desk.
        .equals("panel.navigation.0.items.0.url", "/admin/forge/posts")
        .equals("panel.loginField", "email")
        .equals("resource.v", 1)
        .equals("auth.user.id", admin.id)
        .missing("auth.user.password");
    assert_eq!(page.form_field(User::name)["component"], "TextInput");
    assert_eq!(page.form_field(User::password)["type"], "password");
    Ok(())
}

#[laravel::test]
async fn each_asset_module_loads_at_its_content_hash(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let page = app.get("/admin/forge").acting_as_past_challenge(&editor).await;
    let modules = page
        .assert_halogen()
        .prop("panel.assetModules")
        .cloned()
        .unwrap_or_default();
    let [extensions, notice] =
        [&modules[0], &modules[1]].map(|module| module["url"].as_str().unwrap_or_default().to_owned());
    // The demo's own module, from `public`, at its content hash.
    assert!(
        extensions.starts_with("/build/halogen-extensions/extensions.js?id="),
        "{extensions}"
    );
    // The Headline notice plugin's, which it embeds and the panel serves as its vendor assets, immutable at its hash.
    assert!(
        notice.starts_with("http://localhost/vendor/headline-notice/headline-notice.js?id="),
        "{notice}"
    );
    app.get(notice.as_str())
        .await
        .assert_ok()
        .assert_header_contains("content-type", "javascript")
        .assert_header_contains("cache-control", "immutable");
    app.get("/vendor/headline-notice/banner.js").await.assert_ok();
    let html = page.text();
    assert!(html.contains(&format!(r#"<link rel="modulepreload" href="{extensions}""#)));
    // The demo's chunks are named by their content hashes, so the import map maps none of them, and the Headline
    // notice plugin's hand-written module, which has no manifest, imports its banner at the banner's own URL. The
    // Barcodes, Email texts, Maps, Media library and Signature plugins' modules have a manifest and names without a
    // hash, so the map gives each its hash.
    let start = html.find(r#"<script type="importmap""#).expect("an import map");
    let map = &html[start + html[start..].find('>').expect("the map's tag") + 1..];
    let map: Value = serde_json::from_str(&map[..map.find("</script>").expect("the map's end")]).expect("the map");
    let imports = map["imports"].as_object().expect("the imports");
    let mapped: BTreeSet<&str> = imports
        .keys()
        .map(String::as_str)
        .filter(|specifier| specifier.starts_with('/') || specifier.starts_with("http"))
        .collect();
    let modules = [
        "barcodes-panel/barcodes-camera",
        "barcodes-panel/barcodes-image",
        "barcodes-panel/barcodes-input",
        "barcodes-panel/barcodes-labels",
        "barcodes-panel/barcodes-scan",
        "barcodes-panel/camera",
        "barcodes-panel/draw",
        "barcodes-panel/icons",
        "barcodes-panel/reader",
        "barcodes-panel/words",
        "email-texts-panel/email-texts-preview",
        "maps-panel/maps-entry",
        "maps-panel/maps-picker",
        "maps-panel/place-map",
        "media-library-panel/crop-editor",
        "media-library-panel/details-editor",
        "media-library-panel/existing-files",
        "media-library-panel/media-texts",
        "media-library-panel/media-upload",
        "media-library-panel/parts",
        "media-library-panel/repeat",
        "media-library-panel/words",
        "signature-panel/paper",
        "signature-panel/signature-entry",
        "signature-panel/signature-field",
    ]
    .map(|name| format!("http://localhost/vendor/{name}.js"));
    assert_eq!(mapped, modules.iter().map(String::as_str).collect());
    for url in &modules {
        let hashed = imports[url].as_str().expect("a URL");
        assert!(hashed.starts_with(&format!("{url}?id=")), "{hashed}");
    }
    // The next meetup's chunk, which the module loads with `import()`, at the name that the manifest gives it.
    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/public/build/halogen-extensions/manifest.json"
        ))
        .expect("the module's manifest"),
    )
    .expect("a Vite manifest");
    let next_meetup = manifest["react/components/next-meetup.tsx"]["file"]
        .as_str()
        .expect("the next meetup's chunk");
    assert_ne!(next_meetup, "next-meetup.js", "the chunk's name holds its hash");
    app.get(format!("/build/halogen-extensions/{next_meetup}"))
        .header("accept-encoding", "br")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "javascript")
        .assert_header("content-encoding", "br")
        .assert_header_contains("cache-control", "immutable");
    // What the panel doesn't name stays the framework's to serve.
    app.get("/build/halogen-extensions/manifest.json").await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn shared_props_carry_no_form_or_table(app: Application) -> laravel::Result<()> {
    fn keys<'a>(value: &'a Value, found: &mut Vec<&'a str>) {
        match value {
            Value::Object(map) => {
                for (key, value) in map {
                    found.push(key);
                    keys(value, found);
                }
            }
            Value::Array(values) => values.iter().for_each(|value| keys(value, found)),
            _ => {}
        }
    }

    let admin = staff(Role::Admin).await?;
    let dashboard = app.get("/admin/forge").acting_as_past_challenge(&admin).await;
    let page = dashboard.assert_inertia();
    let shared = &page.page().metadata.shared_props;
    assert!(shared.contains(&"panel".to_owned()), "{shared:?}");
    // A deferred prop, such as the sidebar's badges, isn't on the page yet.
    for (prop, value) in shared.iter().filter_map(|prop| Some((prop, page.prop(prop)?))) {
        let mut found = Vec::new();
        keys(value, &mut found);
        assert!(
            !found.contains(&"form") && !found.contains(&"table"),
            "{prop}: {found:?}"
        );
    }
    Ok(())
}

#[laravel::test]
async fn a_visit_skips_the_schema_the_browser_already_has(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let index = app
        .halogen()
        .tenant(&forge)
        .index::<CategoryResource>()
        .acting_as_past_challenge(&editor)
        .await;
    let page = index.assert_halogen();
    let once = &page.page().metadata.once_props;
    let (key, state) = once
        .iter()
        .find(|(key, _)| key.starts_with("halogen.schema.categories."))
        .expect("the schema is a once prop");
    assert_eq!(state.prop, "resource");

    let create = app
        .halogen()
        .tenant(&forge)
        .create::<CategoryResource>()
        .acting_as_past_challenge(&editor)
        .header("x-inertia", "true")
        .header("x-inertia-version", &page.page().version)
        .header("x-inertia-except-once-props", key)
        .await;
    let create = create.assert_halogen();
    // The sections are a simple resource, whose create modal opens over the list.
    create.component("Halogen/Resources/Index").missing("resource");
    assert!(create.page().metadata.once_props.contains_key(key));

    app.halogen()
        .tenant(&forge)
        .create::<CategoryResource>()
        .acting_as_past_challenge(&editor)
        .header("x-inertia", "true")
        .header("x-inertia-version", &page.page().version)
        .header("x-inertia-except-once-props", "halogen.schema.categories.stale")
        .await
        .assert_halogen()
        .resource::<CategoryResource>();
    Ok(())
}
