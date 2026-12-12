//! What the reference app has no place for yet: a custom page and a dashboard that join a cluster.
//! They live under the cluster's path, start their breadcrumbs with its, show its sub-navigation,
//! whose badges load after the page, and run their header actions there. The cluster's own item
//! takes a badge, and the home dashboard stays out of a cluster, as a page that its registration
//! files in a cluster stays out of a navigation group.

use std::future::Future;
use std::panic::{AssertUnwindSafe, catch_unwind};

use halogen::action::{PageAction, PageActions};
use halogen::cluster::ClusterInfo;
use halogen::custom::CustomPage;
use halogen::testing::prelude::*;
use halogen::widgets::Widgets;
use halogen::{
    Action, ActionDefinition, ActionResult, AssetModule, Badge, Cluster, Dashboard, NavigationItem, Panel, PanelPage,
    Renderer, any_user, schema,
};
use laravel::auth::{Access, Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::json;

#[path = "support/renderer/mod.rs"]
mod renderer;

use renderer::Fixture;

#[derive(Clone, Serialize)]
struct User {
    id: i64,
    reads_metrics: bool,
    reads_reports: bool,
}

impl Authenticatable for User {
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

/// The session guard's provider, which finds no user: each request is sent `acting_as` its user.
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

/// Opens both members.
const EDITOR: User = User {
    id: 1,
    reads_metrics: true,
    reads_reports: true,
};
/// Opens the dashboard alone.
const ANALYST: User = User {
    id: 2,
    reads_metrics: true,
    reads_reports: false,
};
/// Opens neither member.
const READER: User = User {
    id: 3,
    reads_metrics: false,
    reads_reports: false,
};

const INSIGHTS: &str = "http://localhost/admin/insights";

struct Insights;

impl Cluster for Insights {
    const SLUG: &'static str = "insights";
    const TITLE: &'static str = "Insights";
}

/// A dashboard of the cluster, first in its sub-navigation.
struct Metrics;

impl PanelPage for Metrics {
    type User = User;
    const SLUG: &'static str = "metrics";
    const CLUSTER: Option<ClusterInfo> = Some(ClusterInfo::of::<Insights>());
}

impl Dashboard for Metrics {
    type Filters = ();

    const TITLE: Option<&'static str> = Some("Metrics");
    const NAVIGATION_SORT: Option<i32> = Some(1);

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        let access = match user.reads_metrics {
            true => Access::allow(),
            false => Access::deny("Only analysts read the metrics."),
        };
        async move { Ok(access) }
    }

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
    }
}

/// A custom page of the cluster, with a badge of the reports to read and a header action.
struct ReportsPage;

impl CustomPage for ReportsPage {
    type User = User;
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "Reports";
    const SLUG: &'static str = "reports";
    const NAVIGATION_SORT: Option<i32> = Some(2);
    const CLUSTER: Option<ClusterInfo> = Some(ClusterInfo::of::<Insights>());

    fn title() -> halogen::i18n::Label {
        "Reports".into()
    }

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        let access = match user.reads_reports {
            true => Access::allow(),
            false => Access::deny("Only editors read the reports."),
        };
        async move { Ok(access) }
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }

    fn navigation_badge(_user: &User) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
        Some(async { Ok(Some(Badge::new(3))) })
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<Share>()
    }
}

/// An action that whoever opens the page may run.
#[derive(Action)]
struct Share;

impl PageAction<ReportsPage> for Share {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Share")
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Shared."))
    }
}

/// A custom page that declares no cluster, which a registration may file in one.
struct ArchivePage;

impl CustomPage for ArchivePage {
    type User = User;
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "Reports";
    const SLUG: &'static str = "archive";

    fn title() -> halogen::i18n::Label {
        "Archive".into()
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }
}

/// The panel's sidebar groups.
#[derive(Clone, Copy, halogen::HasLabel)]
enum Desk {
    Reading,
}

/// A home dashboard that names a cluster, which the boot refuses.
struct Home;

impl PanelPage for Home {
    type User = User;
    const SLUG: &'static str = "";
    const CLUSTER: Option<ClusterInfo> = Some(ClusterInfo::of::<Insights>());
}

impl Dashboard for Home {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
    }
}

/// A panel whose cluster has a dashboard and a custom page, with a badge on the cluster's item that
/// counts the user's id.
fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .dashboard::<Metrics>()
        .custom_page::<ReportsPage>()
        .navigation_item(
            NavigationItem::cluster::<Insights>().badge_with(|user: User| async move { Ok(Some(Badge::new(user.id))) }),
        )
        .asset_module(
            AssetModule::embedded::<Fixture>(
                "extensions",
                laravel::embed!("tests/support/renderer/extensions"),
                "extensions.js",
            )
            .pages(["Reports"]),
        )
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

/// The report that `panel` fails to boot with.
fn boot_report(panel: &Panel<User>) -> String {
    let panic = catch_unwind(AssertUnwindSafe(|| assert_panel_boots(panel))).expect_err("the panel boots");
    *panic.downcast::<String>().expect("the report")
}

fn breadcrumbs(title: &str) -> serde_json::Value {
    json!([{ "title": "Insights", "url": INSIGHTS }, { "title": title }])
}

#[test]
fn a_panel_with_a_dashboard_and_a_custom_page_in_a_cluster_boots() {
    assert_panel_boots(&panel());
}

#[test]
fn the_boot_keeps_the_home_dashboard_out_of_a_cluster() {
    let report = boot_report(&panel().dashboard::<Home>());
    assert!(
        report.contains("Home is the home dashboard and joins the cluster `Insights`"),
        "{report}"
    );
}

#[test]
fn the_boot_keeps_a_page_that_its_registration_files_in_a_cluster_out_of_a_navigation_group() {
    assert_panel_boots(&panel().custom_page_with::<ArchivePage>(|page| page.cluster(ClusterInfo::of::<Insights>())));
    let report = boot_report(&panel().custom_page_with::<ArchivePage>(|page| {
        page.cluster(ClusterInfo::of::<Insights>())
            .navigation_group(&Desk::Reading)
    }));
    assert!(
        report.contains("the page `ArchivePage` joins the cluster `Insights` and the navigation group `Reading`"),
        "{report}"
    );
}

#[laravel::test(app = create)]
async fn a_dashboard_and_a_custom_page_live_under_the_clusters_path(app: Application) {
    app.halogen()
        .page::<Metrics>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Dashboard")
        .equals("dashboard.url", "/admin/insights/metrics")
        .equals("breadcrumbs", breadcrumbs("Metrics"))
        .equals(
            "subNavigation",
            json!([
                { "label": "Metrics", "url": format!("{INSIGHTS}/metrics"), "isActive": true },
                { "label": "Reports", "url": format!("{INSIGHTS}/reports") },
            ]),
        );
    app.halogen()
        .page::<ReportsPage>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Reports")
        .equals("title", "Reports")
        .equals("breadcrumbs", breadcrumbs("Reports"))
        .equals("subNavigation.1.isActive", true)
        .assert_page_action_enabled::<Share>();
    for path in ["/admin/metrics", "/admin/reports"] {
        app.get(path).acting_as(&EDITOR).await.assert_not_found();
    }
    app.halogen::<User>()
        .call_page_action::<ReportsPage, Share>(())
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
}

#[laravel::test(app = create)]
async fn the_clusters_path_and_sub_navigation_hold_the_members_the_user_may_open(app: Application) {
    app.get("/admin/insights")
        .acting_as(&EDITOR)
        .await
        .assert_redirect_to("/admin/insights/metrics");
    app.halogen()
        .page::<Metrics>()
        .acting_as(&ANALYST)
        .await
        .assert_halogen()
        .equals(
            "subNavigation",
            json!([{ "label": "Metrics", "url": format!("{INSIGHTS}/metrics"), "isActive": true }]),
        );
    app.halogen()
        .page::<ReportsPage>()
        .acting_as(&ANALYST)
        .await
        .assert_forbidden();
    app.get("/admin/insights").acting_as(&READER).await.assert_forbidden();
}

#[laravel::test(app = create)]
async fn the_sub_navigations_badges_load_after_the_page_for_the_members_the_user_may_open(app: Application) {
    let page = app
        .halogen()
        .page::<Metrics>()
        .acting_as(&EDITOR)
        .await
        .assert_halogen()
        .missing("subNavigationBadges")
        .clone();
    page.deferred("default", &["subNavigationBadges"])
        .load_deferred_props()
        .await
        .equals(
            "subNavigationBadges",
            json!({ format!("{INSIGHTS}/reports"): { "label": "3" } }),
        );

    let page = app
        .halogen()
        .page::<Metrics>()
        .acting_as(&ANALYST)
        .await
        .assert_halogen()
        .clone();
    page.deferred("default", &["subNavigationBadges"])
        .load_deferred_props()
        .await
        .equals("subNavigationBadges", json!({}));
}

#[laravel::test(app = create)]
async fn the_clusters_item_shows_its_badge_to_those_who_may_open_a_member(app: Application) {
    app.get("/admin")
        .acting_as(&EDITOR)
        .await
        .assert_halogen()
        .equals("panel.navigation.0.items.0.label", "Insights")
        .equals("panel.navigation.0.items.0.url", "/admin/insights")
        .missing("panel.navigation.0.items.1");
    for (user, badges) in [
        (EDITOR, json!({ "/admin/insights": { "label": "1" } })),
        (ANALYST, json!({ "/admin/insights": { "label": "2" } })),
        (READER, json!({})),
    ] {
        app.get("/admin")
            .acting_as(&user)
            .await
            .assert_halogen()
            .reload_only(&["navigationBadges"])
            .await
            .equals("navigationBadges", badges);
    }
}
