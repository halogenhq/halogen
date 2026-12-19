//! The Health plugin conforms to the panel's plugin contract, and in an application of its own it
//! names its checks as the Go edition does, shows the checks' results, the runs before them and the
//! sidebar's count, words what laravel-health's own checks find in the panel's locale, runs the
//! checks within its rate limit, says when a run is paused or fails, keeps the results from a user
//! who can't see them and the run from one who can't run them, and registers laravel-health beside
//! another Spatie package. The tests run on SQLite, or on the database that `DATABASE_URL` names.

use std::sync::Arc;

use halogen::i18n::Catalog;
use halogen::testing::prelude::*;
use halogen::testing::{assert_plugin_conforms, plugin_app};
use halogen::widgets::Widgets;
use halogen::{AbilitySubject, Admin, Dashboard, Panel, PanelPage, Plugin, Status, any_user};
use halogen_health::spatie_health::checks::{
    CallbackCheck, DatabaseCheck, DatabaseConnectionCountCheck, DatabaseDiagnostics, DebugModeCheck, LaravelDatabase,
    UsedDiskSpaceCheck,
};
use halogen_health::spatie_health::config::HealthConfig;
use halogen_health::spatie_health::integration::{HealthFactory, run};
use halogen_health::spatie_health::stores::ResultStore;
use halogen_health::spatie_health::{
    Check, CheckResult, Context, Error, RegisteredCheck, Result, RunOptions, Snapshot,
};
use halogen_health::{
    CheckUser, Health, HealthChecks, HealthPage, HealthSummary, HealthText, HealthUser, RunHealthChecks,
};
use halogen_react::React;
use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::db;
use laravel::foundation::Providers;
use laravel::hash::PasswordHash;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};
use spatie_package_tools::Package;

/// Someone whom the application lets into the panel, and whom it lets see the results and run the
/// checks, or not.
#[derive(Clone, Debug, Serialize)]
struct Member {
    id: i64,
    sees: bool,
    runs: bool,
}

impl Authenticatable for Member {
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

impl HealthUser for Member {
    fn can_view_health(&self) -> bool {
        self.sees
    }

    fn can_run_health_checks(&self) -> bool {
        self.runs
    }
}

const ADMIN: Member = Member {
    id: 1,
    sees: true,
    runs: true,
};
const VIEWER: Member = Member {
    id: 2,
    sees: true,
    runs: false,
};
const STAFF: Member = Member {
    id: 3,
    sees: false,
    runs: false,
};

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

/// A store that refuses every run, as a full disk or a lost connection would.
struct Refuses;

impl ResultStore for Refuses {
    fn save(&mut self, _snapshot: &Snapshot) -> Result<()> {
        Err(Error::Invalid("the store refuses the run".to_owned()))
    }

    fn latest(&self) -> Result<Option<Snapshot>> {
        Ok(None)
    }
}

fn checks(health: &mut halogen_health::spatie_health::Health) -> Result<()> {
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
}

/// The panel's home, where the plugin's summary shows.
struct Home;

impl PanelPage for Home {
    type User = Member;
    const SLUG: &'static str = "";
}

impl Dashboard for Home {
    type Filters = ();

    fn widgets(widgets: Widgets<Member>) -> Widgets<Member> {
        widgets
    }
}

fn panel(health: Health) -> Panel<Member> {
    Panel::new(any_user::<Member>)
        .renderer::<React>()
        .dashboard::<Home>()
        .plugin_with(health)
}

fn create() -> Application {
    application(panel(Health::new(checks)))
}

/// The application whose panel runs each action in a transaction, which the checks can't join.
fn create_with_transactions() -> Application {
    application(panel(Health::new(checks)).database_transactions())
}

fn create_with_a_store_that_refuses() -> Application {
    application(panel(Health::new(|health| {
        checks(health)?;
        health.stores.push(Box::new(Refuses));
        Ok(())
    })))
}

/// The application whose panel speaks Vietnamese, with a check that keeps laravel-health's name and label, and
/// one that the application labels.
fn in_vietnamese() -> Application {
    application(
        panel(Health::new(|health| {
            health.checks([
                RegisteredCheck::new(Finds(|| {
                    CheckResult::make()
                        .warning("The disk is almost full (82% used).")
                        .short_summary("82%")
                }))
                .name("UsedDiskSpace"),
                RegisteredCheck::new(Finds(|| CheckResult::make().ok("")))
                    .name("Database")
                    .label("Primary database"),
            ])?;
            Ok(())
        }))
        .translations("vi", "{}")
        .locale("vi".to_owned()),
    )
}

/// A database that the checks can't reach, with more connections than they allow.
struct Overloaded;

impl DatabaseDiagnostics for Overloaded {
    fn ping(&self, _connection: &str) -> Result<()> {
        Err(Error::Invalid("connection refused".to_owned()))
    }

    fn database_size_mb(&self, _connection: &str) -> Result<f64> {
        Ok(0.0)
    }

    fn table_size_mb(&self, _connection: &str, _table: &str) -> Result<f64> {
        Ok(0.0)
    }

    fn connection_count(&self, _connection: &str) -> Result<u64> {
        Ok(60)
    }
}

/// The application whose panel speaks Vietnamese, with laravel-health's own checks finding what they warn of, one
/// that crashes and one of the application's own.
fn with_findings_in_vietnamese() -> Application {
    application(
        panel(Health::new(|health| {
            let database: Arc<dyn DatabaseDiagnostics> = Arc::new(Overloaded);
            health.checks([
                DatabaseCheck::new(database.clone()).registered(),
                DatabaseConnectionCountCheck::new(database).registered(),
                UsedDiskSpaceCheck::new()
                    .warn_when_used_space_is_above_percentage(0)
                    .fail_when_used_space_is_above_percentage(100)
                    .registered(),
                CallbackCheck::new("Cache", |_: &Context<'_>| {
                    Err(Error::Invalid("the store is gone".to_owned()))
                })
                .registered(),
                RegisteredCheck::new(Finds(|| {
                    CheckResult::make()
                        .failed("The search index is stale.")
                        .short_summary("Stale")
                }))
                .name("SearchIndex"),
            ])?;
            Ok(())
        }))
        .translations("vi", "{}")
        .locale("vi".to_owned()),
    )
}

/// The application calls the plugin's page "Server health", as it keeps the words in `lang/vendor/health/en.json`.
fn reworded() -> Application {
    application(panel(Health::new(checks)).catalog_translations::<HealthText>("en", r#"{ "health": "Server health" }"#))
}

fn application(panel: Panel<Member>) -> Application {
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel).with_env("HEALTH_NOTIFICATIONS_ENABLED", "false");
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
    .create()
}

fn run_checks(app: &Application, member: &Member) -> TestRequest {
    app.halogen()
        .call_page_action::<HealthPage<Member>, RunHealthChecks>(())
        .acting_as(member)
        .from("/admin/health")
}

async fn runs() -> u64 {
    db::table("health_history").count().await.expect("the runs")
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<CheckUser, React>(Health::default());
    let as_the_readme = Health::new(|health| {
        health.checks([
            DebugModeCheck::new().registered(),
            UsedDiskSpaceCheck::new().registered(),
        ])?;
        Ok(())
    })
    .navigation_group("Administration");
    assert_plugin_conforms::<CheckUser, React>(as_the_readme);
}

/// The names that a roles plugin grants, the same in the Go edition's test, with what a user who sees the results
/// and can't run the checks gets of each.
#[laravel::test(app = create)]
async fn the_panel_lists_the_plugins_checks_by_name(_app: Application) -> laravel::Result<()> {
    let panel = laravel::resolve::<Panel<Member>>().await?;
    let mut listed = Vec::new();
    for ability in panel.abilities() {
        let allowed = panel.allows(&VIEWER, &ability).await?;
        listed.push((ability.subject().clone(), ability.ability().name(), allowed));
    }
    let health = || AbilitySubject::Page("health".to_owned());
    assert_eq!(
        listed,
        [
            (AbilitySubject::Panel, "HealthPolicy::view".to_owned(), Some(true)),
            (health(), "HealthPolicy::view".to_owned(), Some(true)),
            (health(), "RunHealthChecks::authorize".to_owned(), Some(false)),
        ]
    );
    Ok(())
}

#[laravel::test(app = reworded)]
async fn the_application_rewords_the_plugins_catalog(app: Application) -> laravel::Result<()> {
    let reworded = app
        .halogen::<Member>()
        .scope(async || Ok(HealthText::Health.message()))
        .await?;
    assert_eq!(reworded, "Server health");
    assert_eq!(
        HealthText::Health.message(),
        "Health",
        "outside the panel's work, the plugin's own words"
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn the_page_is_empty_before_the_first_run(app: Application) {
    let page = app
        .get("/admin/health")
        .acting_as(&ADMIN)
        .await
        .assert_ok()
        .assert_halogen();
    page.assert_widget_visible::<HealthChecks<Member>>()
        .assert_page_action_visible::<RunHealthChecks>();
    let checks = page.widget_data::<HealthChecks<Member>>().await;
    assert!(checks.stats.is_empty());
    page.reload_only(&["navigationBadges"])
        .await
        .equals("navigationBadges", json!({}));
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
    run_checks(&app, &ADMIN)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "1 check needs attention.");

    let page = app
        .get("/admin/health")
        .acting_as(&ADMIN)
        .await
        .assert_ok()
        .assert_halogen();
    let checks = page.widget_data::<HealthChecks<Member>>().await;
    let cards: Vec<_> = checks
        .stats
        .iter()
        .map(|stat| (stat.label.as_str(), stat.value.clone()))
        .collect();
    assert_eq!(
        cards,
        [
            ("Database", "3 ms".into()),
            ("Connection", "Healthy".into()),
            ("Disk space", "82%".into())
        ]
    );
    page.equals("table.records.total", 1)
        .equals("table.records.data.0.status", "warning")
        .equals("table.records.data.0.problems", "Disk space");
    page.reload_only(&["navigationBadges"]).await.equals(
        "navigationBadges",
        json!({ "/admin/health": { "label": "1", "color": "danger" } }),
    );

    let home = app.get("/admin").acting_as(&ADMIN).await.assert_ok().assert_halogen();
    let summary = home.widget_data::<HealthSummary<Member, Admin>>().await;
    assert_eq!(summary.stats[0].label, "Checks that need attention");
    assert_eq!(summary.stats[0].value, 1);
    assert!(
        summary.stats[0]
            .url
            .as_deref()
            .is_some_and(|url| url.ends_with("/admin/health"))
    );
}

#[laravel::test(app = in_vietnamese)]
async fn a_built_in_check_reads_in_the_panels_locale_and_one_that_the_application_labels_keeps_its_label(
    app: Application,
) {
    run_checks(&app, &ADMIN)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "1 kiểm tra cần chú ý.");
    let page = app
        .get("/admin/health")
        .acting_as(&ADMIN)
        .await
        .assert_ok()
        .assert_halogen();
    let checks = page.widget_data::<HealthChecks<Member>>().await;
    let labels: Vec<_> = checks.stats.iter().map(|stat| stat.label.as_str()).collect();
    assert_eq!(labels, ["Dung lượng đĩa đã dùng", "Primary database"]);
    page.equals("table.resource.table.heading", "Các lần chạy")
        .equals("table.records.data.0.problems", "Dung lượng đĩa đã dùng");
}

#[laravel::test(app = with_findings_in_vietnamese)]
async fn what_the_built_in_checks_find_reads_in_the_panels_locale_with_its_numbers(app: Application) {
    run_checks(&app, &ADMIN).await.assert_redirect();
    let page = app
        .get("/admin/health")
        .acting_as(&ADMIN)
        .await
        .assert_ok()
        .assert_halogen();
    let checks = page.widget_data::<HealthChecks<Member>>().await;
    let cards: Vec<_> = checks
        .stats
        .iter()
        .map(|stat| (stat.label.as_str(), stat.value.clone(), stat.description.as_deref()))
        .collect();
    let used = cards[2]
        .1
        .as_str()
        .and_then(|value| value.strip_suffix('%'))
        .expect("the disk's percentage");
    assert!(used.parse::<u8>().is_ok(), "{used}");
    let disk_is_almost_full = format!("Đĩa sắp đầy (đã dùng {used}%).");
    assert_eq!(
        cards,
        [
            (
                "Cơ sở dữ liệu",
                "Đang lỗi".into(),
                Some("Không kết nối được với cơ sở dữ liệu.")
            ),
            (
                "Kết nối cơ sở dữ liệu",
                "60 kết nối".into(),
                Some("Có quá nhiều kết nối cơ sở dữ liệu (60).")
            ),
            (
                "Dung lượng đĩa đã dùng",
                format!("{used}%").into(),
                Some(disk_is_almost_full.as_str())
            ),
            ("Bộ nhớ đệm", "Chưa chạy xong".into(), Some("Nhật ký có ghi lỗi.")),
            ("Search Index", "Stale".into(), Some("The search index is stale.")),
        ]
    );
}

#[laravel::test(app = create)]
async fn the_history_lists_the_runs_newest_first_a_page_at_a_time(app: Application) -> laravel::Result<()> {
    let factory = laravel::resolve::<HealthFactory>().await?;
    for _ in 0..11 {
        run(&factory, RunOptions::default()).await?;
    }
    let ids = |rows: Option<&Value>| -> Vec<i64> {
        rows.and_then(Value::as_array)
            .map(|rows| rows.iter().filter_map(|row| row["id"].as_i64()).collect())
            .unwrap_or_default()
    };

    let first = app
        .get("/admin/health")
        .acting_as(&ADMIN)
        .await
        .assert_ok()
        .assert_halogen();
    first.equals("table.records.total", 11);
    let newest = ids(first.prop("table.records.data"));
    assert_eq!(newest.len(), 10);
    assert!(newest.is_sorted_by(|a, b| a > b), "{newest:?}");

    let second = app
        .get("/admin/health?table%5Bpage%5D=2")
        .acting_as(&ADMIN)
        .await
        .assert_ok()
        .assert_halogen();
    let oldest = ids(second.prop("table.records.data"));
    assert_eq!(oldest.len(), 1);
    assert!(oldest[0] < newest[9], "{oldest:?} after {newest:?}");
    Ok(())
}

#[laravel::test(app = create)]
async fn a_user_runs_the_checks_five_times_a_minute(app: Application) {
    for _ in 0..5 {
        run_checks(&app, &ADMIN).await.assert_redirect();
    }
    run_checks(&app, &ADMIN)
        .await
        .assert_status(429)
        .assert_header_present("retry-after");
    assert_eq!(runs().await, 5);
}

#[laravel::test(app = create)]
async fn a_run_while_the_checks_are_paused_says_so(app: Application) {
    app.command("health:pause").await.assert_successful();
    run_checks(&app, &ADMIN)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "The checks are paused.");
    assert_eq!(runs().await, 0);
}

#[laravel::test(app = create_with_a_store_that_refuses)]
async fn a_run_that_fails_is_reported_and_says_so(app: Application) {
    let ran = run_checks(&app, &ADMIN).follow_redirects().await;
    ran.assert_reported::<Error>();
    ran.assert_halogen()
        .assert_notified(Status::Danger, "The checks didn't finish.");
}

#[laravel::test(app = create)]
async fn a_user_who_sees_the_results_and_cant_run_the_checks(app: Application) {
    let page = app
        .get("/admin/health")
        .acting_as(&VIEWER)
        .await
        .assert_ok()
        .assert_halogen();
    page.assert_widget_visible::<HealthChecks<Member>>()
        .assert_page_action_hidden::<RunHealthChecks>();
    run_checks(&app, &VIEWER).await.assert_forbidden();
    assert_eq!(runs().await, 0);
}

#[laravel::test(app = create)]
async fn a_user_who_cant_see_the_results_gets_none_of_them(app: Application) {
    app.get("/admin/health").acting_as(&STAFF).await.assert_forbidden();
    run_checks(&app, &STAFF).await.assert_forbidden();
    app.get("/admin")
        .acting_as(&STAFF)
        .await
        .assert_ok()
        .assert_halogen()
        .assert_widget_hidden::<HealthSummary<Member, Admin>>();
    assert_eq!(runs().await, 0);
}

/// The settings of the other package.
#[derive(Clone, Debug, PartialEq)]
struct OtherConfig(&'static str);

/// Another plugin whose service provider is a package of Spatie's tools, as laravel-health's is.
#[derive(Default)]
struct OtherPackage;

impl Plugin<Member> for OtherPackage {
    const ID: &'static str = "other";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(Package::new("other").config_defaults(OtherConfig("other")));
    }

    fn register(&self, panel: Panel<Member>, _config: &()) -> Panel<Member> {
        panel
    }
}

/// The application whose panel adds the other plugin first, since Laravel keeps the first provider of a type.
fn create_beside_another_package() -> Application {
    application(
        Panel::new(any_user::<Member>)
            .renderer::<React>()
            .dashboard::<Home>()
            .plugin::<OtherPackage>()
            .plugin_with(Health::new(checks)),
    )
}

#[laravel::test(app = create_beside_another_package)]
async fn laravel_health_registers_beside_another_spatie_package(app: Application) -> laravel::Result<()> {
    assert_eq!(app.config().get::<OtherConfig>(), Some(&OtherConfig("other")));
    assert!(app.config().get::<HealthConfig>().is_some());
    assert_eq!(runs().await, 0);
    app.command("health:list")
        .await
        .assert_successful()
        .assert_output_contains("No health check results yet");
    Ok(())
}
