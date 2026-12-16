//! The Forge's house style keeps the theme contract on React's stylesheet, and a panel serves and layers it, in an
//! application of its own on Halogen's plugin harness.

use halogen::testing::{FixtureUser, assert_theme_conforms, plugin_app};
use halogen::{Panel, any_user};
use halogen_forge_theme::Forge;
use halogen_react::React;
use laravel::Application;
use laravel::testing::prelude::*;

fn create() -> Application {
    let panel = Panel::new(any_user::<FixtureUser>)
        .renderer::<React>()
        .theme_preset::<Forge>();
    plugin_app(env!("CARGO_MANIFEST_DIR"), panel).create()
}

#[test]
fn the_theme_conforms() {
    assert_theme_conforms::<Forge, React>();
}

#[laravel::test(app = create)]
async fn the_panel_serves_and_links_the_theme(app: Application) {
    app.get("/vendor/forge-theme/theme.css").await.assert_ok();
    let html = app.get("/admin/login").await.assert_ok().text();
    assert!(html.contains("/vendor/forge-theme/theme.css?id="), "{html}");
}
