//! Theme presets, through the fixture themes of `support/themes`: a panel serves a theme's files under its ID, links
//! its stylesheet after the renderer's at its content hash with the theme's colors after it and the panel's own
//! last, takes the theme's density unless it sets one, and fails to boot on a theme that loads what it can't serve.

use std::panic::{AssertUnwindSafe, catch_unwind};

use halogen::csp::Directive;
use halogen::testing::assert_panel_boots;
use halogen::testing::prelude::*;
use halogen::{Colors, Density, Panel, Renderer, Theme, any_user, schema};
use laravel::auth::{Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::hash::PasswordHash;
use laravel::testing::prelude::*;
use serde::Serialize;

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

/// The provider of the session guard, which finds no user: the pages that these tests visit are a guest's.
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

/// Softer corners and a violet primary, with a compact density and a success color of its own.
struct Soft;

impl Theme for Soft {
    const ID: &'static str = "soft-theme";
    const ASSETS: Embedded = laravel::embed!("tests/support/themes/soft");
    const DENSITY: Option<Density> = Some(Density::Compact);

    fn colors() -> Colors {
        Colors::new().success("#15803d")
    }
}

/// Another theme that takes Soft's ID.
struct Twin;

impl Theme for Twin {
    const ID: &'static str = "soft-theme";
    const ASSETS: Embedded = Soft::ASSETS;
}

/// A theme that loads fonts from another origin, the public directory and files that it lacks.
struct Broken;

impl Theme for Broken {
    const ID: &'static str = "broken-theme";
    const ASSETS: Embedded = laravel::embed!("tests/support/themes/broken");
}

/// A panel with Soft, added twice, and a primary color of its own.
fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .theme_preset::<Soft>()
        .colors(Colors::new().primary("#1447e6"))
        .theme_preset::<Soft>()
}

fn application(panel: Panel<User>) -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(Users);
        })
        .with_auth(|auth, _| {
            auth.session::<Users>();
        })
        .with_providers(|providers| {
            providers.add(panel);
        })
        .create()
}

fn create() -> Application {
    application(panel())
}

fn comfortable() -> Application {
    application(panel().density(Density::Comfortable))
}

/// The report that `panel` fails to boot with.
fn boot_report(panel: &Panel<User>) -> String {
    let panic = catch_unwind(AssertUnwindSafe(|| assert_panel_boots(panel))).expect_err("the panel boots");
    *panic.downcast::<String>().expect("the report")
}

#[test]
fn a_panel_with_a_theme_preset_boots() {
    assert_panel_boots(&panel());
}

#[laravel::test(app = create)]
async fn the_page_layers_the_theme_between_the_renderers_stylesheet_and_the_panels_colors(app: Application) {
    let html = app.get("/admin/login").await.assert_ok().text();
    let position = |needle: &str| html.find(needle).unwrap_or_else(|| panic!("no `{needle}`: {html}"));
    let renderer = position(r#"href="http://localhost/vendor/halogen-fixture/app.css?id="#);
    let theme = position(r#"href="http://localhost/vendor/soft-theme/theme.css?id="#);
    let theme_colors = position(":root{--success:#");
    let panel_colors = position(":root{--primary:#");
    assert!(
        renderer < theme && theme < theme_colors && theme_colors < panel_colors,
        "{html}"
    );
    assert_eq!(
        html.matches("/vendor/soft-theme/theme.css").count(),
        1,
        "a theme added twice layers once"
    );
}

#[laravel::test(app = create)]
async fn the_panel_serves_the_themes_files_under_its_id(app: Application) {
    app.get("/vendor/soft-theme/theme.css")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "css");
    app.get("/vendor/soft-theme/density.css").await.assert_ok();
    app.get("/vendor/soft-theme/fonts/soft.woff2").await.assert_ok();
    app.get("/vendor/soft-theme/missing.css").await.assert_not_found();
}

#[laravel::test(app = create)]
async fn the_panel_takes_the_themes_density(app: Application) {
    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_halogen()
        .equals("panel.density", "compact");
}

#[laravel::test(app = comfortable)]
async fn the_panels_own_density_wins_over_the_themes(app: Application) {
    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_halogen()
        .equals("panel.density", "comfortable");
}

#[test]
fn a_theme_that_loads_what_the_panel_cannot_serve_fails_the_boot() {
    let panel = || {
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .theme_preset::<Broken>()
    };
    let report = boot_report(&panel());
    for problem in [
        "- the theme `Broken`: `theme.css` loads `../outside.css`, which is outside the theme's files",
        "- the theme `Broken`: `theme.css` loads `https://fonts.example.com/broken.woff2` from an origin that the \
         panel's Content Security Policy doesn't allow for `font-src`",
        "- the theme `Broken`: `theme.css` loads `/fonts/broken.woff2` from the application's public directory",
        "- the theme `Broken`: `theme.css` loads `fonts/missing.woff2`, but the theme's files have no \
         `fonts/missing.woff2`: embed it",
    ] {
        assert!(report.contains(problem), "{report}");
    }

    // An origin that the panel's policy allows loads.
    let report =
        boot_report(&panel().content_security_policy(|csp| csp.add(Directive::FontSrc, ["https://fonts.example.com"])));
    assert!(!report.contains("https://fonts.example.com"), "{report}");
}

#[test]
fn two_themes_of_one_id_fail_the_boot() {
    let report = boot_report(&panel().theme_preset::<Twin>());
    assert!(
        report.contains(
            "- the themes `Soft` and `Twin` share the ID `soft-theme`, which names the files the panel serves of each"
        ),
        "{report}"
    );
}
