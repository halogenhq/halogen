//! The Media library plugin conforms to the panel's plugin contract, and a panel serves its asset module,
//! in an application of its own on Halogen's plugin harness. The tests run on SQLite, or on the
//! database that `DATABASE_URL` names.

use halogen::testing::{FixtureUser, assert_plugin_conforms, plugin_app};
use halogen::{Panel, any_user};
use halogen_media_library::MediaLibrary;
use halogen_react::React;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;

fn create() -> Application {
    let panel = Panel::new(any_user::<FixtureUser>)
        .renderer::<React>()
        .plugin::<MediaLibrary>();
    let app: ApplicationBuilder = plugin_app(env!("CARGO_MANIFEST_DIR"), panel);
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
    .create()
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<FixtureUser, React>(MediaLibrary);
}

#[laravel::test(app = create)]
async fn the_panel_serves_the_plugins_module(app: Application) {
    app.get("/vendor/example/example.js").await.assert_ok();
}
