//! The Health plugin conforms to the panel's plugin contract, and in an application of its own it
//! shows the checks' results and the runs before them, runs the checks, keeps both from a user who
//! can't see them, and registers laravel-health beside another Spatie package. The tests run on
//! SQLite, or on the database that `DATABASE_URL` names.

use std::sync::Arc;

use halogen::testing::prelude::*;
use halogen::testing::{FixtureUser, assert_plugin_conforms, plugin_app};
use halogen::widgets::Widgets;
use halogen::{Admin, Dashboard, Panel, PanelPage, Plugin, Status, any_user};
use halogen_health::spatie_health::checks::{DatabaseCheck, DebugModeCheck, LaravelDatabase, UsedDiskSpaceCheck};
use halogen_health::spatie_health::config::HealthConfig;
use halogen_health::spatie_health::{Check, CheckResult, Context, RegisteredCheck, Result};
use halogen_health::{Health, HealthChecks, HealthPage, HealthPolicy, HealthSummary, HealthUser, RunHealthChecks};
use halogen_react::React;
use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::db;
use laravel::foundation::Providers;
use laravel::hash::PasswordHash;
use laravel::testing::prelude::*;
use serde::Serialize;
use spatie_package_tools::Package;

/// A check that always finds the same.
struct Finds(fn() -> CheckResult);

impl Check for Finds {
    fn default_name(&self) -> &'static str {
        "Finds"
    }

    fn run(&self, _context: &Context<'_>) -> Result<CheckResult> {
        Ok((self.0)())
    }
}

fn health() -> Health {
    Health::new(|health| {
        health.checks([
            RegisteredCheck::new(Finds(|| CheckResult::make().ok("").short_summary("3 ms")))
                .name("database")
                .label("Database"),
            // A query of its own, from the thread that runs the checks.
            DatabaseCheck::new(Arc::new(LaravelDatabase))
                .registered()
                .name("connection")
                .label("Connection"),
            RegisteredCheck::new(Finds(|| {
                CheckResult::make()
                    .warning("The disk is almost full (82% used).")
                    .short_summary("82%")
            }))
            .name("disk")
            .label("Disk space"),
        ])?;
        Ok(())
    })
}

/// The panel's home, where the plugin's summary shows.
struct Home;

impl PanelPage for Home {
    type User = FixtureUser;
    const SLUG: &'static str = "";
}

impl Dashboard for Home {
    type Filters = ();

    fn widgets(widgets: Widgets<FixtureUser>) -> Widgets<FixtureUser> {
        widgets
    }
}

fn panel() -> Panel<FixtureUser> {
    Panel::new(any_user::<FixtureUser>)
        .renderer::<React>()
        .dashboard::<Home>()
        .plugin_with(health())
}

fn create() -> Application {
    application(panel())
}

/// The application whose panel runs each action in a transaction, which the checks can't join.
fn create_with_transactions() -> Application {
    application(panel().database_transactions())
}

fn application(panel: Panel<FixtureUser>) -> Application {
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel).with_env("HEALTH_NOTIFICATIONS_ENABLED", "false");
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
    .create()
}

fn ada() -> FixtureUser {
    FixtureUser::new(1, "Ada")
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<FixtureUser, React>(Health::default());
    let as_the_readme = Health::new(|health| {
        health.checks([
            DebugModeCheck::new().registered(),
            UsedDiskSpaceCheck::new().registered().label("Disk space"),
        ])?;
        Ok(())
    })
    .navigation_group("Administration");
    assert_plugin_conforms::<FixtureUser, React>(as_the_readme);
}

#[laravel::test(app = create)]
async fn the_page_is_empty_before_the_first_run(app: Application) {
    let page = app
        .get("/admin/health")
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen();
    page.assert_widget_visible::<HealthChecks<FixtureUser>>()
        .assert_page_action_visible::<RunHealthChecks>();
    let checks = page.widget_data::<HealthChecks<FixtureUser>>().await;
    assert!(checks.stats.is_empty());
}

#[laravel::test(app = create)]
async fn running_the_checks_shows_their_results_and_keeps_the_run(app: Application) {
    runs_the_checks(app).await;
}

#[laravel::test(app = create_with_transactions)]
async fn the_checks_run_on_a_panel_with_transactions(app: Application) {
    runs_the_checks(app).await;
}

async fn runs_the_checks(app: Application) {
    let ada = ada();
    app.halogen()
        .call_page_action::<HealthPage<FixtureUser>, RunHealthChecks>(())
        .acting_as(&ada)
        .from("/admin/health")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "1 check needs attention.");

    let page = app
        .get("/admin/health")
        .acting_as(&ada)
        .await
        .assert_ok()
        .assert_halogen();
    let checks = page.widget_data::<HealthChecks<FixtureUser>>().await;
    let cards: Vec<_> = checks
        .stats
        .iter()
        .map(|stat| (stat.label.as_str(), stat.value.clone()))
        .collect();
    assert_eq!(
        cards,
        [
            ("Database", "3 ms".into()),
            ("Connection", "ok".into()),
            ("Disk space", "82%".into())
        ]
    );
    page.equals("table.records.total", 1)
        .equals("table.records.data.0.problems", "Disk space");

    let home = app.get("/admin").acting_as(&ada).await.assert_ok().assert_halogen();
    let summary = home.widget_data::<HealthSummary<FixtureUser, Admin>>().await;
    assert_eq!(summary.stats[0].label, "Checks that need attention");
    assert_eq!(summary.stats[0].value, 1);
    assert!(
        summary.stats[0]
            .url
            .as_deref()
            .is_some_and(|url| url.ends_with("/admin/health"))
    );
}

/// Someone on the staff, whom the application lets into the panel and not to its health.
#[derive(Clone, Serialize)]
struct Staff {
    id: i64,
}

impl Authenticatable for Staff {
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

impl HealthUser for Staff {
    fn can_view_health(&self) -> bool {
        false
    }
}

#[test]
fn a_user_who_cant_see_the_results_cant_run_the_checks() {
    let staff = Staff { id: 2 };
    assert!(!HealthPolicy::view(&staff).allowed());
    assert!(!HealthPolicy::run(&staff).allowed());
}

/// The settings of the other package.
#[derive(Clone, Debug, PartialEq)]
struct OtherConfig(&'static str);

/// Another plugin whose service provider is a package of Spatie's tools, as laravel-health's is.
#[derive(Default)]
struct OtherPackage;

impl Plugin<FixtureUser> for OtherPackage {
    const ID: &'static str = "other";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(Package::new("other").config_defaults(OtherConfig("other")));
    }

    fn register(&self, panel: Panel<FixtureUser>, _config: &()) -> Panel<FixtureUser> {
        panel
    }
}

/// The application whose panel adds the other plugin first, since Laravel keeps the first provider of a type.
fn create_beside_another_package() -> Application {
    application(
        Panel::new(any_user::<FixtureUser>)
            .renderer::<React>()
            .dashboard::<Home>()
            .plugin::<OtherPackage>()
            .plugin_with(health()),
    )
}

#[laravel::test(app = create_beside_another_package)]
async fn laravel_health_registers_beside_another_spatie_package(app: Application) -> laravel::Result<()> {
    assert_eq!(app.config().get::<OtherConfig>(), Some(&OtherConfig("other")));
    assert!(app.config().get::<HealthConfig>().is_some());
    assert_eq!(db::table("health_history").count().await?, 0);
    app.command("health:list")
        .await
        .assert_successful()
        .assert_output_contains("No health check results yet");
    Ok(())
}
