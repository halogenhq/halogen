//! What the reference app has no place for: a panel whose home is another page (`Panel::home_url`),
//! and the dashboards that its boot refuses: one at a slug without a title, one beside a `home_url`,
//! one whose widget is placed on a resource's page, and one that offers a widget which nobody may add.
//! Beside them, what the page and the test kit say of a widget that fails, in debug mode and outside it.

use halogen::i18n::Label;
use halogen::testing::prelude::*;
use halogen::widgets::{Context, StatsOverviewWidget, Widget, WidgetPage, Widgets};
use halogen::{Dashboard, Panel, PanelPage, any_user};
use laravel::lang;
use laravel::testing::prelude::*;

pub mod support;

use support::renderer::Fixture;
use support::{User, Write, boot_report};

const USER: User = User::new(1, "Ann");

/// A widget without figures, described to its user.
#[derive(Widget)]
struct Figures;

impl Widget for Figures {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    fn description(context: &Context<'_, Self>) -> Option<String> {
        Some(lang::get!("Read by :name", name = context.user().name))
    }

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        Ok(StatsOverviewWidget::new([]))
    }
}

/// A dashboard at a slug of its own.
struct Reports;

impl PanelPage for Reports {
    type User = User;
    const SLUG: &'static str = "reports";

    fn title() -> Label {
        "Reports".into()
    }
}

impl Dashboard for Reports {
    type Filters = ();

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

/// A home dashboard with a title, which its sidebar item takes.
struct Newsroom;

impl PanelPage for Newsroom {
    type User = User;
    const SLUG: &'static str = "";

    fn title() -> Label {
        "Newsroom".into()
    }
}

impl Dashboard for Newsroom {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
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

    fn title() -> Label {
        "Placed".into()
    }
}

impl Dashboard for Placed {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<Figures>(|widget| widget.on(WidgetPage::Index))
    }
}

/// A dashboard that offers a widget, which nobody may add in a panel without dashboard layouts.
struct Offering;

impl PanelPage for Offering {
    type User = User;
    const SLUG: &'static str = "offering";

    fn title() -> Label {
        "Offering".into()
    }
}

impl Dashboard for Offering {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<Figures>(|widget| widget.hidden_by_default())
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
        .equals("dashboard.widgets.0.name", "figures")
        .equals("dashboard.widgets.0.description", "Read by Ann");
}

fn titled() -> Application {
    support::create(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .dashboard::<Newsroom>(),
    )
}

#[laravel::test(app = titled)]
async fn a_home_dashboards_title_names_the_panels_home(app: Application) {
    app.halogen()
        .page::<Newsroom>()
        .acting_as(&USER)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("dashboard.title", "Newsroom")
        .equals("panel.homeLabel", "Newsroom");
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
    assert!(report.contains("give it a `title`"), "{report}");

    let report = boot_report(&Panel::new(any_user::<User>).renderer::<Fixture>().dashboard::<Placed>());
    assert!(report.contains("`figures`"), "{report}");
    assert!(report.contains("`on`"), "{report}");

    let report = boot_report(
        &Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .dashboard::<Offering>(),
    );
    assert!(
        report.contains("Offering's widget `figures` is `hidden_by_default`, and nobody can add it there"),
        "{report}"
    );
}

fn several() -> Application {
    support::configure(panel())
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .id::<Write>()
                    .path("/write")
                    .renderer::<Fixture>()
                    .dashboard::<Home>(),
            );
        })
        .create()
}

#[laravel::test(app = several)]
async fn a_dashboard_gives_its_url_in_the_panel_that_registers_it(app: Application) {
    let _ = app;
    assert_eq!(Reports::url().unwrap(), "http://localhost/admin/reports");
    assert_eq!(Home::url_in::<Write>().unwrap(), "http://localhost/write");
    assert!(Reports::url_in::<Write>().is_err());
}

/// A widget whose content fails.
#[derive(Widget)]
struct Broken;

impl Widget for Broken {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        Err(laravel::Error::msg("no such column: views"))
    }
}

/// A dashboard of a widget that fails.
struct Failing;

impl PanelPage for Failing {
    type User = User;
    const SLUG: &'static str = "failing";

    fn title() -> Label {
        "Failing".into()
    }
}

impl Dashboard for Failing {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<Broken>()
    }
}

fn failing(debug: &str) -> Application {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .dashboard::<Failing>()
        .home_url("/admin/failing");
    support::configure(panel).with_env("APP_DEBUG", debug).create()
}

fn failing_in_debug() -> Application {
    failing("true")
}

fn failing_in_production() -> Application {
    failing("false")
}

#[laravel::test(app = failing_in_debug)]
async fn a_widget_that_fails_says_why_in_debug_mode(app: Application) {
    let page = app.halogen().page::<Failing>().acting_as(&USER).await.assert_halogen();
    let widget = page.reload_only(&["widget:broken"]).await;
    let error = widget
        .prop("widget:broken.widgetError")
        .and_then(serde_json::Value::as_str);
    assert!(
        error.is_some_and(|error| error.contains("no such column: views")),
        "{error:?}"
    );
}

#[laravel::test(app = failing_in_debug)]
#[should_panic(expected = "expected the data of the widget in `widget:broken`, but it failed: no such column: views")]
async fn a_test_that_reads_a_widget_that_fails_fails_with_its_error(app: Application) {
    let page = app.halogen().page::<Failing>().acting_as(&USER).await.assert_halogen();
    page.widget_data::<Broken>().await;
}

#[laravel::test(app = failing_in_production)]
async fn a_widget_that_fails_keeps_its_error_to_the_log_elsewhere(app: Application) {
    // `reload_only` refuses a reload that lacks the prop.
    let response = app
        .get("/admin/failing")
        .header("x-inertia", "true")
        .header("x-inertia-version", app.halogen::<User>().asset_version().await)
        .header("x-inertia-partial-component", "Halogen/Dashboard")
        .header("x-inertia-partial-data", "widget:broken")
        .acting_as(&USER)
        .await;
    response.assert_ok().assert_dont_see("no such column");
    let page = response.assert_inertia();
    page.missing("widget:broken");
    assert_eq!(page.page().metadata.rescued_props, ["widget:broken"]);
}
