//! A plugin crate's tests, on the application that `halogen::testing::plugin_app` builds
//! around the tests' users. It names nothing of the shop's, which keeps the shop's own
//! authentication pages out of the plugin's application.

// Stand in for the plugin crates under test.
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

mod announcements {
    use halogen::{Panel, PanelId, PanelUser, Plugin, schema};
    pub trait AnnouncementsUser: PanelUser {
        fn can_publish_announcements(&self) -> bool;
    }
    #[derive(Default)]
    pub struct Announcements;
    impl<U: AnnouncementsUser, P: PanelId> Plugin<U, P> for Announcements {
        const ID: &'static str = "announcements";
        const SCHEMA: u32 = schema::VERSION;
        type Config = ();
        fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
            panel
        }
    }
}

//#region test-and-deploy/test-extensions/3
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
//#endregion test-and-deploy/test-extensions/3

//#region test-and-deploy/test-extensions/tests-own-user
use announcements::{Announcements, AnnouncementsUser};
use laravel::auth::Authenticatable;
use laravel::hash::PasswordHash;
use serde::Serialize;

/// A colleague, whom the announcements let publish when they edit.
#[derive(Clone, Serialize)]
pub struct Colleague {
    pub id: i64,
    pub edits: bool,
}

impl Authenticatable for Colleague {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl AnnouncementsUser for Colleague {
    fn can_publish_announcements(&self) -> bool {
        self.edits
    }
}

pub fn colleagues() -> Application {
    let panel = Panel::new(any_user::<Colleague>)
        .renderer::<React>()
        .plugin::<Announcements>();
    plugin_app(env!("CARGO_MANIFEST_DIR"), panel).create()
}

#[laravel::test(app = colleagues)]
async fn a_reader_opens_the_dashboard_and_publishes_nothing(app: Application) {
    let reader = Colleague {
        id: 2,
        edits: false,
    };
    assert!(!reader.can_publish_announcements());
    app.get("/admin").acting_as(&reader).await.assert_ok();
}
//#endregion test-and-deploy/test-extensions/tests-own-user
