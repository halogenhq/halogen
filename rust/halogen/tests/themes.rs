//! Theme presets, through the fixture themes of `support/themes`: a panel serves a theme's files under its ID, links
//! its stylesheet after the renderer's at its content hash with the theme's colors after it and the panel's own
//! last, takes the theme's density unless it sets one, and fails to boot on a theme that loads what it can't serve.

use halogen::csp::Directive;
use halogen::testing::prelude::*;
use halogen::{Colors, Density, Panel, Theme, ThemeMode, any_user};
use laravel::embed::Embedded;
use laravel::testing::prelude::*;

pub mod support;

use support::renderer::Fixture;
use support::{User, boot_report};

/// Softer corners and a violet primary, with a compact density and a success color of its own.
struct Soft;

impl Theme for Soft {
    const ID: &'static str = "soft-theme";
    const CONTRACT: u32 = 3;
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
    const CONTRACT: u32 = 3;
    const ASSETS: Embedded = Soft::ASSETS;
}

/// A theme that loads fonts from another origin, the public directory and files that it lacks.
struct Broken;

impl Theme for Broken {
    const ID: &'static str = "broken-theme";
    const CONTRACT: u32 = 3;
    const ASSETS: Embedded = laravel::embed!("tests/support/themes/broken");
}

/// A theme written for a theme contract that this Halogen doesn't draw.
struct Ahead;

impl Theme for Ahead {
    const ID: &'static str = "ahead-theme";
    const CONTRACT: u32 = 4;
    const ASSETS: Embedded = Soft::ASSETS;
}

/// A panel with Soft, added twice, and a primary color of its own.
fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .theme_preset::<Soft>()
        .colors(Colors::new().primary("#1447e6"))
        .theme_preset::<Soft>()
}

fn create() -> Application {
    support::create(panel())
}

fn comfortable() -> Application {
    support::create(panel().density(Density::Comfortable))
}

#[laravel::test(app = create)]
async fn the_page_layers_the_theme_between_the_renderers_stylesheet_and_the_panels_colors(app: Application) {
    let html = app.get("/admin/login").await.assert_ok().text();
    let position = |needle: &str| html.find(needle).unwrap_or_else(|| panic!("no `{needle}`: {html}"));
    let renderer = position(r#"href="http://localhost/vendor/halogen-fixture/app.css?id="#);
    let theme = position(r#"href="http://localhost/vendor/soft-theme/theme.css?id="#);
    let theme_colors = position(":root{--success-");
    let panel_colors = position(":root{--primary-");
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
    let report = boot_report(&panel().content_security_policy(Directive::FontSrc, ["https://fonts.example.com"]));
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

#[test]
fn a_theme_for_another_version_of_the_theme_contract_fails_the_boot() {
    let report = boot_report(&panel().theme_preset::<Ahead>());
    assert!(
        report.contains(
            "- the theme `Ahead`: it targets version 4 of the theme contract, but this Halogen draws version 3: update \
             Halogen to a release that draws version 4, or take the theme's release for version 3"
        ),
        "{report}"
    );
}

/// A theme whose muted text fades into light surfaces.
struct Faded;

impl Theme for Faded {
    const ID: &'static str = "faded-theme";
    const CONTRACT: u32 = 3;
    const ASSETS: Embedded = laravel::embed!("tests/support/themes/faded");
}

fn create_faded() -> Application {
    support::create(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .theme_preset::<Faded>()
            .default_theme_mode(ThemeMode::Light)
            .without_theme_switcher(),
    )
}

#[laravel::test(app = create_faded)]
async fn the_doctor_lists_the_colors_that_a_look_leaves_hard_to_read(app: Application) {
    let faded = "`--muted-foreground` on `--background` is ";
    let doctor = app.command("halogen:doctor").await;
    doctor
        .assert_error_output_contains("Colors that are hard to read")
        .assert_output_contains(faded);
    assert!(!doctor.output().contains("in dark mode"), "{}", doctor.output());

    // Halogen's own look keeps the rules, so the renderer's stylesheet alone isn't measured.
    let plain = support::create(Panel::new(any_user::<User>).renderer::<Fixture>());
    let doctor = plain.command("halogen:doctor").await;
    assert!(!doctor.output().contains(faded), "{}", doctor.output());
}
