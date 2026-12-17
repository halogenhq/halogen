//! What the reference app has no place for yet: a custom page and a dashboard that join a cluster.
//! They live under the cluster's path, start their breadcrumbs with its, show its sub-navigation,
//! whose badges load after the page, and run their header actions there. The cluster's own item
//! takes a badge, and the home dashboard stays out of a cluster, as a member of one stays out of a
//! navigation group, whether it declares one or its registration gives it one. A plugin's placement in
//! a cluster drops its group.

use std::future::Future;

use halogen::action::{PageAction, PageActions};
use halogen::cluster::ClusterInfo;
use halogen::custom::CustomPage;
use halogen::testing::assert_panel_boots;
use halogen::testing::prelude::*;
use halogen::widgets::Widgets;
use halogen::{
    Action, ActionDefinition, ActionResult, AssetModule, Badge, Cluster, Dashboard, NavigationItem, Panel, PanelPage,
    Placement, any_user,
};
use laravel::auth::Access;
use laravel::testing::prelude::*;
use serde_json::json;

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User, boot_report};

const ANALYST: User = {
    let mut analyst = User::new(2, "Bao");
    analyst.reads_metrics = true;
    analyst
};
const READER: User = User::new(3, "Chi");

const INSIGHTS: &str = "/admin/insights";

struct Insights;

impl Cluster for Insights {
    const SLUG: &'static str = "insights";

    fn title() -> halogen::i18n::Label {
        "Insights".into()
    }
}

/// A dashboard of the cluster, first in its sub-navigation.
struct Metrics;

impl PanelPage for Metrics {
    type User = User;
    const SLUG: &'static str = "metrics";
    const NAVIGATION_SORT: Option<i32> = Some(1);
    const CLUSTER: Option<ClusterInfo> = Some(ClusterInfo::of::<Insights>());

    fn title() -> halogen::i18n::Label {
        "Metrics".into()
    }
}

impl Dashboard for Metrics {
    type Filters = ();

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        let access = if user.reads_metrics {
            Access::allow()
        } else {
            Access::deny("Only analysts read the metrics.")
        };
        async move { Ok(access) }
    }

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
    }
}

/// A custom page of the cluster, with a badge of the reports to read and a header action.
struct ReportsPage;

impl PanelPage for ReportsPage {
    type User = User;
    const SLUG: &'static str = "reports";
    const NAVIGATION_SORT: Option<i32> = Some(2);
    const CLUSTER: Option<ClusterInfo> = Some(ClusterInfo::of::<Insights>());

    fn title() -> halogen::i18n::Label {
        "Reports".into()
    }
}

impl CustomPage for ReportsPage {
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "Reports";

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        let access = if user.reads_reports {
            Access::allow()
        } else {
            Access::deny("Only editors read the reports.")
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

impl PanelPage for ArchivePage {
    type User = User;
    const SLUG: &'static str = "archive";

    fn title() -> halogen::i18n::Label {
        "Archive".into()
    }
}

impl CustomPage for ArchivePage {
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "Reports";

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

/// A dashboard of the cluster that names a sidebar group too, which the boot refuses.
struct Trends;

impl PanelPage for Trends {
    type User = User;
    const SLUG: &'static str = "trends";
    const CLUSTER: Option<ClusterInfo> = Some(ClusterInfo::of::<Insights>());

    fn title() -> halogen::i18n::Label {
        "Trends".into()
    }

    fn navigation_group() -> Option<halogen::i18n::Label> {
        Some(Desk::Reading.into())
    }
}

impl Dashboard for Trends {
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
            AssetModule::embedded(
                Fixture,
                "extensions",
                laravel::embed!("tests/support/renderer/extensions"),
                "extensions.js",
            )
            .pages(["Reports"]),
        )
}

fn create() -> Application {
    support::create(panel())
}

/// The panel, with the archive where a plugin's placement files it: in the cluster, though the
/// placement holds a group too.
fn placed() -> Application {
    let placement = Placement::default()
        .navigation_group(Desk::Reading)
        .cluster::<Insights>();
    support::create(panel().custom_page_with::<ArchivePage>(move |page| page.placement(&placement)))
}

fn breadcrumbs(title: &str) -> serde_json::Value {
    json!([{ "title": "Insights", "url": INSIGHTS }, { "title": title }])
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
fn the_boot_keeps_a_clusters_member_out_of_a_navigation_group() {
    assert_panel_boots(&panel().custom_page_with::<ArchivePage>(|page| page.cluster(ClusterInfo::of::<Insights>())));
    let report = boot_report(&panel().custom_page_with::<ArchivePage>(|page| {
        page.cluster(ClusterInfo::of::<Insights>())
            .navigation_group(Desk::Reading)
    }));
    assert!(
        report.contains("the page `ArchivePage` joins the cluster `Insights` and the navigation group `Reading`"),
        "{report}"
    );
    let report = boot_report(&panel().dashboard::<Trends>());
    assert!(
        report.contains("the dashboard `Trends` joins the cluster `Insights` and the navigation group `Reading`"),
        "{report}"
    );
}

#[laravel::test(app = placed)]
async fn a_placement_in_a_cluster_files_the_page_there_without_its_group(app: Application) {
    app.get(format!("{INSIGHTS}/archive"))
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("breadcrumbs", breadcrumbs("Archive"))
        .equals("panel.navigation.0.items.0.url", INSIGHTS)
        .missing("panel.navigation.0.items.1")
        .missing("panel.navigation.1");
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
