//! What the reference app has no place for: a panel whose home is another page (`Panel::home_url`),
//! and the dashboards that its boot refuses: one at a slug without a title, one beside a `home_url`,
//! and one whose widget is placed on a resource's page.

use std::panic::{AssertUnwindSafe, catch_unwind};

use halogen::testing::prelude::*;
use halogen::widgets::{Context, StatsOverviewWidget, Widget, WidgetPage, Widgets};
use halogen::{Dashboard, Panel, PanelPage, Renderer, any_user, schema};
use laravel::auth::{Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::testing::prelude::*;
use serde::Serialize;

#[path = "support/renderer/mod.rs"]
mod renderer;

use renderer::Fixture;

#[derive(Clone, Serialize)]
struct User {
    id: i64,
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

const USER: User = User { id: 1 };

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
