//! The renderer contract, through a fixture renderer over a static bundle: a panel boots with it,
//! serves its bundle under its namespace, links its files from the root view with a preload of the
//! first page's chunks and a prefetch of the panel's other pages', and resolves the import map to
//! Halogen's neutral specifiers and the fixture's alone, beside the chunks of the host's embedded
//! asset module from its Vite manifest; the framework's debug page of a server error takes the
//! panel's policy with the rest; and the boot fails, naming the cause, without a renderer, with a
//! bundle whose `version.json` is of another schema version, and with a bundle that lacks a file of
//! the contract.

use halogen::{AssetModule, Panel, Renderer, any_user, schema};
use laravel::embed::Embedded;
use laravel::testing::prelude::*;
use serde_json::{Map, Value};

pub mod support;

use support::renderer::Fixture;
use support::{User, boot_report};

/// A panel drawn by the fixture, with a host's asset module that Vite built, whose page has the
/// import map.
fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .asset_module(AssetModule::embedded(
            Fixture,
            "extensions",
            laravel::embed!("tests/support/renderer/extensions"),
            "extensions.js",
        ))
}

fn create() -> Application {
    support::create(panel())
}

/// A panel route that fails, as a bug in a host's handler does.
async fn failing() -> laravel::Result<&'static str> {
    Err(laravel::abort(500))
}

/// The panel in debug mode, with a route of the host's that fails.
fn debugging() -> Application {
    support::configure(panel().routes(|route| {
        route.get("/failing", failing);
    }))
    .with_env("APP_DEBUG", "true")
    .create()
}

/// The URL in `html` of the bundle's `file`, at its content hash.
fn versioned<'a>(html: &'a str, file: &str) -> &'a str {
    let prefix = format!("http://localhost/vendor/halogen-fixture/{file}?id=");
    let start = html
        .find(&prefix)
        .unwrap_or_else(|| panic!("no versioned {file}: {html}"));
    &html[start..start + html[start..].find('"').expect("a closing quote")]
}

#[laravel::test(app = create)]
async fn the_root_view_links_the_renderers_files(app: Application) {
    let html = app.get("/admin/login").await.assert_ok().text();
    let (fonts, stylesheet, script) = (
        html.find(versioned(&html, "fonts.css")).unwrap(),
        html.find(versioned(&html, "app.css")).unwrap(),
        html.find(versioned(&html, "app.js")).unwrap(),
    );
    assert!(fonts < stylesheet && stylesheet < script, "{html}");
    assert!(html.contains(
        r#"<script type="module" data-cfasync="false" src="http://localhost/vendor/halogen-fixture/app.js?id="#
    ));
    // The safe areas' insets are 0 on iOS unless the page covers the whole screen.
    assert!(
        html.contains(r#"<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">"#)
    );
}

#[laravel::test(app = create)]
async fn the_root_view_preloads_the_first_pages_chunks_before_the_script(app: Application) {
    let html = app.get("/admin/login").await.assert_ok().text();
    let meta = r#"<meta property="csp-nonce" nonce=""#;
    let nonce = &html[html.find(meta).expect("the page's nonce") + meta.len()..];
    let nonce = &nonce[..nonce.find('"').expect("a closing quote")];
    let preload = |file: &str| {
        let link = format!(
            r#"<link rel="modulepreload" href="http://localhost/vendor/halogen-fixture/assets/{file}" nonce="{nonce}">"#
        );
        html.find(&link)
            .unwrap_or_else(|| panic!("no preload of {file}: {html}"))
    };
    // The entry's import, then the login page's chunk and its import that the entry doesn't share.
    let (shell, page, form) = (preload("shell.js"), preload("Auth-Login.js"), preload("form.js"));
    let script = html
        .find(r#"<script type="module" data-cfasync="false" src="#)
        .expect("the script");
    assert!(shell < page && page < form && form < script, "{html}");
    assert_eq!(html.matches("assets/shell.js").count(), 1, "{html}");
    // The messages come first, at the hash that the browser keeps them under.
    let catalog = html
        .find(r#"<link rel="modulepreload" href="/admin/lang/en.js?id="#)
        .unwrap_or_else(|| panic!("no preload of the messages: {html}"));
    let tag = &html[catalog..catalog + html[catalog..].find('>').expect("the tag's end")];
    assert!(
        catalog < shell && tag.ends_with(&format!(r#" nonce="{nonce}""#)),
        "{html}"
    );
}

/// The panel of an application whose Vite dev server runs.
fn beside_vite(debug: &str) -> Application {
    let base = std::env::temp_dir().join(format!("halogen-vite-{}-{debug}", std::process::id()));
    std::fs::create_dir_all(base.join("public")).unwrap();
    std::fs::write(base.join("public/hot"), "http://[::1]:5173\n").unwrap();
    support::configure(panel())
        .for_testing(base)
        .with_env("APP_DEBUG", debug)
        .create()
}

fn debugging_beside_vite() -> Application {
    beside_vite("true")
}

fn released_beside_vite() -> Application {
    beside_vite("false")
}

/// Whether the login page loads Vite's client and Laravel's reload script, whose policy lets them connect.
async fn reloads(app: &Application) -> [bool; 3] {
    let page = app.get("/admin/login").await;
    page.assert_ok();
    let policy = page.header("content-security-policy").expect("the panel's policy");
    let connects = policy.contains("connect-src 'self' ws:;");
    let html = page.text();
    [
        connects,
        html.contains(r#"<script type="module" src="http://[::1]:5173/@vite/client" nonce=""#),
        html.contains("laravel:restarted"),
    ]
}

#[laravel::test(app = debugging_beside_vite)]
async fn an_open_page_reloads_with_the_application_while_vite_runs(app: Application) {
    assert_eq!(reloads(&app).await, [true; 3]);
}

#[laravel::test(app = released_beside_vite)]
async fn a_release_ignores_a_hot_file(app: Application) {
    assert_eq!(reloads(&app).await, [false; 3]);
}

/// The files of the bundle that `html` prefetches, in order.
fn prefetched(html: &str) -> Vec<&str> {
    html.split(r#"<link rel="prefetch" as="script" crossorigin href="http://localhost/vendor/halogen-fixture/"#)
        .skip(1)
        .map(|rest| &rest[..rest.find('"').expect("a closing quote")])
        .collect()
}

#[laravel::test(app = create)]
async fn the_root_view_prefetches_the_panels_other_pages(app: Application) {
    // A guest's next page is one of the panel's: the login page has the chunk of each, but no guest page's, nor the
    // error page's, nor the shared chunk, which it preloads, nor the screens', which load on intent.
    let html = app.get("/admin/login").await.assert_ok().text();
    assert_eq!(
        prefetched(&html),
        [
            "assets/Dashboard.js",
            "assets/Pages-Show.js",
            "assets/Resources-Index.js",
            "assets/Resources-Create.js",
            "assets/Resources-Edit.js",
            "assets/Resources-View.js",
            "assets/Resources-Related.js",
            "assets/Activity-Index.js",
        ]
    );
}

#[laravel::test(app = create)]
async fn the_import_map_has_halogens_specifiers_and_the_renderers_alone(app: Application) {
    let html = app.get("/admin/login").await.assert_ok().text();
    let start = html
        .find(r#"<script type="importmap" data-cfasync="false""#)
        .expect("an import map");
    let map = &html[start + html[start..].find('>').unwrap() + 1..];
    let map: Map<String, Value> = serde_json::from_str(&map[..map.find("</script>").unwrap()]).unwrap();
    let imports = map["imports"].as_object().expect("the imports");
    let mut specifiers: Vec<&str> = imports
        .keys()
        .map(String::as_str)
        .filter(|specifier| !specifier.starts_with("http://"))
        .collect();
    specifiers.sort_unstable();
    assert_eq!(
        specifiers,
        [
            "@halogenhq/core",
            "@halogenhq/core/registry",
            "@halogenhq/fixture",
            "@inertiajs/core",
            "@tiptap/core"
        ]
    );
    for (specifier, entry) in [
        ("@halogenhq/core", "runtime/halogen-core.js"),
        ("@halogenhq/core/registry", "runtime/halogen-core-registry.js"),
        ("@inertiajs/core", "runtime/inertia-core.js"),
        ("@tiptap/core", "runtime/tiptap-core.js"),
        ("@halogenhq/fixture", "runtime/fixture.js"),
    ] {
        let url = imports[specifier].as_str().unwrap();
        assert!(
            url.starts_with(&format!("http://localhost/vendor/halogen-fixture/{entry}?id=")),
            "{specifier}: {url}"
        );
    }
}

#[laravel::test(app = create)]
async fn an_embedded_modules_chunks_load_at_their_hashes_from_its_manifest(app: Application) {
    let html = app.get("/admin/login").await.assert_ok().text();
    let start = html
        .find(r#"<script type="importmap" data-cfasync="false""#)
        .expect("an import map");
    let map = &html[start + html[start..].find('>').unwrap() + 1..];
    let map: Map<String, Value> = serde_json::from_str(&map[..map.find("</script>").unwrap()]).unwrap();
    let imports = map["imports"].as_object().expect("the imports");
    // The chunk that the module imports and the page's chunk that it loads with `import()`, each at
    // the hash that the vendor route caches for good.
    for chunk in ["shared-B1x2.js", "reports-C3y4.js"] {
        let url = format!("http://localhost/vendor/extensions/{chunk}");
        let versioned = imports[&url]
            .as_str()
            .unwrap_or_else(|| panic!("no entry of {chunk}: {map:?}"));
        assert!(versioned.starts_with(&format!("{url}?id=")), "{versioned}");
        app.get(versioned)
            .await
            .assert_ok()
            .assert_header_contains("cache-control", "immutable");
    }
    assert!(!imports.contains_key("http://localhost/vendor/extensions/manifest.json"));
    // The module, then the chunk that it imports statically.
    let module = html
        .find(r#"<link rel="modulepreload" href="http://localhost/vendor/extensions/extensions.js?id="#)
        .expect("the module's preload");
    let shared = html
        .find(r#"<link rel="modulepreload" href="http://localhost/vendor/extensions/shared-B1x2.js?id="#)
        .expect("the static import's preload");
    assert!(module < shared, "{html}");
    assert!(!html.contains(r#"<link rel="modulepreload" href="http://localhost/vendor/extensions/reports"#));
}

#[laravel::test(app = debugging)]
async fn the_debug_page_of_a_server_error_runs_under_the_panels_policy(app: Application) {
    let response = app.get("/admin/failing").await;
    response.assert_status(500);
    let policy = response.header("content-security-policy").expect("the panel's policy");
    let nonce = policy
        .split("'nonce-")
        .nth(1)
        .and_then(|rest| rest.split('\'').next())
        .expect("the policy's nonce");
    assert!(
        response.text().contains(&format!(r#"<style nonce="{nonce}">"#)),
        "{policy}"
    );
}

#[laravel::test(app = create)]
async fn a_file_that_the_build_compressed_goes_out_as_it_is(app: Application) {
    let url = "/vendor/halogen-fixture/app.css";
    let copy = include_bytes!("support/renderer/dist/app.css.br");
    let compressed = app.get(url).header("accept-encoding", "gzip, deflate, br, zstd").await;
    compressed
        .assert_ok()
        .assert_header("content-type", "text/css; charset=utf-8")
        .assert_header("content-encoding", "br")
        .assert_header("vary", "Accept-Encoding");
    assert_eq!(compressed.text(), String::from_utf8_lossy(copy));

    // A client without Brotli gets the plain file, compressed as it accepts.
    app.get(url)
        .header("accept-encoding", "gzip, br;q=0")
        .await
        .assert_ok()
        .assert_header("content-encoding", "gzip")
        .assert_header("vary", "Accept-Encoding");
    let plain = app.get(url).await;
    plain.assert_ok().assert_header_missing("content-encoding");
    assert_eq!(
        plain.text(),
        String::from_utf8_lossy(include_bytes!("support/renderer/dist/app.css"))
    );

    // Every encoding has the one tag of the file's content.
    let etag = plain.header("etag").expect("the file's tag").to_owned();
    assert_eq!(compressed.header("etag"), Some(etag.as_str()));
    let fresh = app
        .get(url)
        .header("accept-encoding", "br")
        .header("if-none-match", etag.as_str())
        .await;
    fresh
        .assert_status(304)
        .assert_header("cache-control", "no-cache")
        .assert_header_missing("content-encoding");
    assert_eq!(fresh.text(), "");
}

#[laravel::test(app = create)]
async fn the_bundle_is_served_under_the_renderers_namespace(app: Application) {
    let html = app.get("/admin/login").await.text();
    app.get(versioned(&html, "app.js"))
        .header("accept-encoding", "br")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "javascript")
        .assert_header_contains("cache-control", "immutable")
        .assert_header("content-encoding", "br");
    app.get("/vendor/halogen-fixture/app.css")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "css")
        .assert_header("cache-control", "no-cache");
    app.get("/vendor/halogen-fixture/runtime/fixture.js")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "javascript");
    app.get("/vendor/halogen-fixture/missing.js").await.assert_not_found();
    app.get("/vendor/halogen-fixture/..%2FCargo.toml")
        .await
        .assert_not_found();
}

#[test]
fn a_panel_without_a_renderer_fails_the_boot() {
    let report = boot_report(&Panel::new(any_user::<User>));
    assert!(
        report.starts_with("the panel at `/admin` can't boot:\n- no renderer draws its pages: choose one with"),
        "{report}"
    );
}

/// The fixture, whose bundle is a `version.json` of schema version 0 alone.
struct Stale;

impl Renderer for Stale {
    const ID: &'static str = "stale";
    const PATH: &'static str = "support::renderer::Stale";
    const PACKAGE: &'static str = Fixture::PACKAGE;
    const STYLESHEET: &'static str = Fixture::STYLESHEET;
    const ASSETS: Embedded = laravel::embed!("tests/support/renderer/stale");
    const DIST: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/support/renderer/stale");
    const SHARED_MODULES: &'static [(&'static str, &'static str)] = &[];
    const EXTENSION: &'static str = Fixture::EXTENSION;
    const PAGES: &'static str = Fixture::PAGES;
    const STUBS: &'static [(&'static str, &'static str)] = Fixture::STUBS;
}

#[test]
fn a_renderer_of_another_schema_version_fails_the_boot() {
    let report = boot_report(&Panel::new(any_user::<User>).renderer::<Stale>());
    assert!(
        report.contains(&format!(
            "- the renderer `stale` (Stale) was built for schema version 0, but this Halogen's is version {}",
            schema::VERSION,
        )),
        "{report}"
    );
}

/// The fixture, whose bundle is its shared entries alone, without the contract's files.
struct Unbuilt;

impl Renderer for Unbuilt {
    const ID: &'static str = "unbuilt";
    const PATH: &'static str = "support::renderer::Unbuilt";
    const PACKAGE: &'static str = Fixture::PACKAGE;
    const STYLESHEET: &'static str = Fixture::STYLESHEET;
    const ASSETS: Embedded = laravel::embed!("tests/support/renderer/dist/runtime");
    const DIST: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/support/renderer/dist/runtime");
    const SHARED_MODULES: &'static [(&'static str, &'static str)] = &[];
    const EXTENSION: &'static str = Fixture::EXTENSION;
    const PAGES: &'static str = Fixture::PAGES;
    const STUBS: &'static [(&'static str, &'static str)] = Fixture::STUBS;
}

#[test]
fn a_bundle_without_a_contract_file_fails_the_boot() {
    let report = boot_report(&Panel::new(any_user::<User>).renderer::<Unbuilt>());
    assert!(
        report.contains(
            "- the renderer `unbuilt` (Unbuilt)'s bundle has no `app.js`, `app.css`, `fonts.css`, `manifest.json`, \
             `version.json`, `runtime/halogen-core.js`, the entry of `@halogenhq/core`, "
        ),
        "{report}"
    );
}
