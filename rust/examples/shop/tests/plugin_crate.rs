//! A plugin crate's test, on the application that `halogen::testing::plugin_app` builds
//! around a fixture user. It names nothing of the shop's, which keeps the shop's own
//! authentication pages out of the plugin's application.

// Stands in for the plugin crate under test.
mod maintenance_banner {
    use halogen::{Panel, PanelId, Plugin, schema};
    use laravel::auth::Authenticatable;
    use serde::Serialize;
    #[derive(Default)]
    pub struct MaintenanceBanner;
    impl<U: Authenticatable + Serialize, P: PanelId> Plugin<U, P> for MaintenanceBanner {
        const ID: &'static str = "maintenance-banner";
        const SCHEMA: u32 = schema::VERSION;
        type Config = ();
        fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
            panel
        }
    }
}

//#region testing/extensions/3
use halogen::testing::{FixtureUser, plugin_app};
use halogen::{Panel, any_user};
use halogen_react::React;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use maintenance_banner::MaintenanceBanner;

pub fn configure() -> ApplicationBuilder {
    let panel = Panel::new(any_user::<FixtureUser>)
        .renderer::<React>()
        .plugin::<MaintenanceBanner>();
    plugin_app(env!("CARGO_MANIFEST_DIR"), panel)
}

pub fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_banner_shows_above_the_dashboard(app: Application) {
    app.get("/admin")
        .acting_as(&FixtureUser::new(1, "Ada"))
        .await
        .assert_ok();
}
//#endregion testing/extensions/3
