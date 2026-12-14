//! What the reference app has no place for: a panel whose home is another page (`Panel::home_url`),
//! and the dashboards that its boot refuses: one at a slug without a title, one beside a `home_url`,
//! and one whose widget is placed on a resource's page.

use halogen::testing::prelude::*;
use halogen::widgets::{Context, StatsOverviewWidget, Widget, WidgetPage, Widgets};
use halogen::{Dashboard, Panel, PanelPage, any_user};
use laravel::testing::prelude::*;

pub mod support;

use support::renderer::Fixture;
use support::{User, boot_report};

const USER: User = User::new(1, "Ann");

/// A widget without figures.
#[derive(Widget)]
struct Figures;

impl Widget for Figures {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        Ok(StatsOverviewWidget::new([]))
    }
}

/// A dashboard at a slug of its own.
struct Reports;

impl PanelPage for Reports {
    type User = User;
    const SLUG: &'static str = "reports";
}

impl Dashboard for Reports {
    type Filters = ();

    const TITLE: Option<&'static str> = Some("Reports");

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<Figures>()
    }
}

/// A home dashboard.
struct Home;

impl PanelPage for Home {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for Home {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<Figures>()
    }
}

/// A dashboard at a slug, which its sidebar item has no title to name.
struct Untitled;

impl PanelPage for Untitled {
    type User = User;
    const SLUG: &'static str = "untitled";
}

impl Dashboard for Untitled {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
    }
}

/// A dashboard whose widget is placed on a resource's list, which a dashboard has none of.
struct Placed;

impl PanelPage for Placed {
    type User = User;
    const SLUG: &'static str = "placed";
}

impl Dashboard for Placed {
    type Filters = ();

    const TITLE: Option<&'static str> = Some("Placed");

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<Figures>(|widget| widget.on(WidgetPage::Index))
    }
}

/// A panel without a home dashboard, whose home is its Reports dashboard.
fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .dashboard::<Reports>()
        .home_url("/admin/reports")
}

fn create() -> Application {
    support::create(panel())
}

#[test]
fn a_panel_whose_home_is_another_page_boots() {
    assert_panel_boots(&panel());
}

#[laravel::test(app = create)]
async fn the_panels_path_leads_to_its_home_and_the_logo_too(app: Application) {
    app.get("/admin")
        .acting_as(&USER)
        .await
        .assert_redirect_to("/admin/reports");
    let page = app
        .halogen()
        .page::<Reports>()
        .acting_as(&USER)
        .await
        .assert_ok()
        .assert_halogen();
    page.component("Halogen/Dashboard")
        .equals("panel.homeUrl", "/admin/reports")
        .equals("dashboard.title", "Reports")
        .equals("dashboard.url", "/admin/reports")
        .equals("dashboard.widgets.0.name", "figures");
}

#[test]
fn the_boot_refuses_a_dashboard_that_claims_what_another_place_has() {
    let report = boot_report(&panel().dashboard::<Home>());
    assert!(
        report.contains("it has a home dashboard and a `home_url`, which both claim the panel's own path"),
        "{report}"
    );

    let report = boot_report(
        &Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .dashboard::<Untitled>(),
    );
    assert!(report.contains("Untitled"), "{report}");
    assert!(report.contains("TITLE"), "{report}");

    let report = boot_report(&Panel::new(any_user::<User>).renderer::<Fixture>().dashboard::<Placed>());
    assert!(report.contains("`figures`"), "{report}");
    assert!(report.contains("`on`"), "{report}");
}
