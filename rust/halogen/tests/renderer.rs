//! The renderer contract, through a fixture renderer over a static bundle: a panel boots with it,
//! serves its bundle under its namespace, links its files from the root view with a preload of the
//! first page's chunks, and resolves the import map to Halogen's neutral specifiers and the
//! fixture's alone; the framework's debug page of
//! a server error takes the panel's policy with the rest; and the boot fails, naming the cause,
//! without a renderer, with one of another schema version, and with a bundle that lacks a file of
//! the contract.

use std::panic::{AssertUnwindSafe, catch_unwind};

use halogen::testing::assert_panel_boots;
use halogen::{AssetModule, Panel, Renderer, any_user, schema};
use laravel::auth::{Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::{Map, Value};

#[path = "support/renderer/mod.rs"]
mod renderer;

use renderer::Fixture;

#[derive(Clone, Serialize)]
struct User;

impl Authenticatable for User {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        1
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

/// The provider of the session guard, which finds no user: the pages that these tests visit are a
/// guest's.
struct Users;

impl UserProvider for Users {
    type User = User;

    async fn find(&self, _id: &i64) -> laravel::Result<Option<User>> {
        Ok(None)
    }

    async fn find_for_login(&self, _login: &str) -> laravel::Result<Option<User>> {
        Ok(None)
    }

    async fn update_password(&self, _user: &User, _password: &PasswordHash) -> laravel::Result<()> {
        Ok(())
    }

    async fn update_remember_token(&self, _user: &User, _token: &str) -> laravel::Result<()> {
        Ok(())
    }
}

/// A panel drawn by the fixture, with a host's asset module, whose page has the import map.
fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .asset_module(AssetModule::embedded::<Fixture>(
            "extensions",
            laravel::embed!("tests/support/renderer/extensions"),
            "extensions.js",
        ))
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(Users);
        })
        .with_auth(|auth, _| {
            auth.session::<Users>();
        })
        .with_providers(|providers| {
            providers.add(panel());
        })
}

fn create() -> Application {
    configure().create()
}

/// A panel route that fails, as a bug in a host's handler does.
async fn failing() -> laravel::Result<&'static str> {
    Err(laravel::abort(500))
}

/// The panel in debug mode, with a route of the host's that fails.
fn debugging() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("APP_DEBUG", "true")
        .with_services(|app| {
            app.instance(Users);
        })
        .with_auth(|auth, _| {
            auth.session::<Users>();
        })
        .with_providers(|providers| {
            providers.add(panel().routes(|route| {
                route.get("/failing", failing);
            }));
        })
        .create()
}

/// The report that `panel` fails to boot with.
fn boot_report(panel: &Panel<User>) -> String {
    let panic = catch_unwind(AssertUnwindSafe(|| assert_panel_boots(panel))).expect_err("the panel boots");
    *panic.downcast::<String>().expect("the report")
}

/// The URL in `html` of the bundle's `file`, at its content hash.
fn versioned<'a>(html: &'a str, file: &str) -> &'a str {
    let prefix = format!("http://localhost/vendor/halogen-fixture/{file}?id=");
    let start = html
        .find(&prefix)
        .unwrap_or_else(|| panic!("no versioned {file}: {html}"));
    &html[start..start + html[start..].find('"').expect("a closing quote")]
}

#[test]
fn a_panel_drawn_by_the_fixture_boots() {
    assert_panel_boots(&panel());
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
    assert!(html.contains(r#"<script type="module" src="http://localhost/vendor/halogen-fixture/app.js?id="#));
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
    let script = html.find(r#"<script type="module" src="#).expect("the script");
    assert!(shell < page && page < form && form < script, "{html}");
    assert_eq!(html.matches("assets/shell.js").count(), 1, "{html}");
    assert!(!html.contains("assets/Dashboard.js"), "{html}");
}

#[laravel::test(app = create)]
async fn the_import_map_has_halogens_specifiers_and_the_renderers_alone(app: Application) {
    let html = app.get("/admin/login").await.assert_ok().text();
    let start = html.find(r#"<script type="importmap""#).expect("an import map");
    let map = &html[start + html[start..].find('>').unwrap() + 1..];
    let map: Map<String, Value> = serde_json::from_str(&map[..map.find("</script>").unwrap()]).unwrap();
    let imports = map["imports"].as_object().expect("the imports");
    let mut specifiers: Vec<&str> = imports.keys().map(String::as_str).collect();
    specifiers.sort_unstable();
    assert_eq!(
        specifiers,
        [
            "@halogenhq/core",
            "@halogenhq/core/registry",
            "@halogenhq/fixture",
            "@inertiajs/core"
        ]
    );
    for (specifier, entry) in [
        ("@halogenhq/core", "runtime/halogen-core.js"),
        ("@halogenhq/core/registry", "runtime/halogen-core-registry.js"),
        ("@inertiajs/core", "runtime/inertia-core.js"),
        ("@halogenhq/fixture", "runtime/fixture.js"),
    ] {
        let url = imports[specifier].as_str().unwrap();
        assert!(
            url.starts_with(&format!("http://localhost/vendor/halogen-fixture/{entry}?id=")),
            "{specifier}: {url}"
        );
    }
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

/// The fixture, built for the next schema version.
struct Stale;

impl Renderer for Stale {
    const ID: &'static str = "stale";
    const PATH: &'static str = "support::renderer::Stale";
    const PACKAGE: &'static str = Fixture::PACKAGE;
    const STYLESHEET: &'static str = Fixture::STYLESHEET;
    const SCHEMA: u32 = schema::VERSION + 1;
    const ASSETS: Embedded = Fixture::ASSETS;
    const DIST: &'static str = Fixture::DIST;
    const SHARED_MODULES: &'static [(&'static str, &'static str)] = Fixture::SHARED_MODULES;
    const EXTENSION: &'static str = Fixture::EXTENSION;
    const PAGES: &'static str = Fixture::PAGES;
    const STUBS: &'static [(&'static str, &'static str)] = Fixture::STUBS;
}

#[test]
fn a_renderer_of_another_schema_version_fails_the_boot() {
    let report = boot_report(&Panel::new(any_user::<User>).renderer::<Stale>());
    assert!(
        report.contains(&format!(
            "- the renderer `stale` (Stale) was built for schema version {}, but this Halogen's is version {}",
            schema::VERSION + 1,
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
    const SCHEMA: u32 = schema::VERSION;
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
             `runtime/halogen-core.js`, the entry of `@halogenhq/core`, "
        ),
        "{report}"
    );
}
