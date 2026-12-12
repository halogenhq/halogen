//! What the reference app has no place for on a schema page: a heading that follows the user, widgets
//! above and below the page's content, a table of a `TableSource`'s rows under it, which its own query
//! pages and the boot holds to what the source can do, the page's typed URL, and a live field of its
//! form, which only a user who may submit the page changes.

use std::panic::{AssertUnwindSafe, catch_unwind};

use halogen::form::{Form, FormState, TextInput};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::widgets::{Context, StatsOverviewWidget, Widget, Widgets};
use halogen::{ActionResult, Input, Page, PageTable, Panel, PanelPage, Renderer, Row, any_user, schema};
use laravel::auth::{Access, Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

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

const USER: User = User { id: 7 };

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

/// Another widget without figures.
#[derive(Widget)]
struct Totals;

impl Widget for Totals {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        Ok(StatsOverviewWidget::new([]))
    }
}

/// A crawl error that a search engine reports.
#[derive(Serialize, Row)]
struct CrawlError {
    #[row(key)]
    url: String,
    clicks: i64,
}

/// Three crawl errors, two to a page.
struct Report;

impl TableSource<User> for Report {
    type Row = CrawlError;

    const SORTABLE: &'static [&'static str] = &["url"];

    async fn records(&self, query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<CrawlError>> {
        let rows = ["/a", "/b", "/c"].map(|url| CrawlError {
            url: url.to_owned(),
            clicks: 1,
        });
        Ok(SourcePage {
            rows: rows
                .into_iter()
                .skip(usize::try_from(query.offset()).unwrap())
                .take(usize::try_from(query.per_page).unwrap())
                .collect(),
            total: Some(3),
        })
    }
}

/// A page whose heading names its user, with a widget above and below it and the report under it.
struct Usage;

impl PanelPage for Usage {
    type User = User;
    const SLUG: &'static str = "usage";
}

impl Page for Usage {
    type Data = ();

    fn title() -> halogen::i18n::Label {
        "Usage".into()
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn heading(user: &User, _data: Option<&()>) -> String {
        format!("Usage of user {}", user.id)
    }

    fn subheading(_user: &User, _data: Option<&()>) -> Option<String> {
        Some("Since the start of the month".to_owned())
    }

    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<Figures>()
    }

    fn footer_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<Totals>()
    }

    fn table() -> Option<PageTable<User>> {
        Some(PageTable::source(
            Report,
            Table::new()
                .columns((TextColumn::new(CrawlError::url), TextColumn::new(CrawlError::clicks)))
                .paginated([2]),
        ))
    }
}

/// A page whose table sorts by a field that its source doesn't sort by.
struct Unsorted;

impl PanelPage for Unsorted {
    type User = User;
    const SLUG: &'static str = "unsorted";
}

impl Page for Unsorted {
    type Data = ();

    fn title() -> halogen::i18n::Label {
        "Unsorted".into()
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn table() -> Option<PageTable<User>> {
        Some(PageTable::source(
            Report,
            Table::new().columns((TextColumn::new(CrawlError::clicks).sortable(),)),
        ))
    }
}

/// What the greetings page's form holds.
#[derive(Input, Serialize, Deserialize)]
struct Greeting {
    name: String,
    #[serde(default)]
    message: Option<String>,
}

/// Fills the greeting's message in from the name it greets.
async fn greet(state: &mut FormState<Greeting>, _user: &User) -> laravel::Result<()> {
    if let Some(name) = state.get(Greeting::name) {
        state.set(Greeting::message, format!("Hello, {name}"));
    }
    Ok(())
}

/// A page whose message fills in from its name, which only `USER` may submit.
struct Greetings;

impl PanelPage for Greetings {
    type User = User;
    const SLUG: &'static str = "greetings";
}

impl Page for Greetings {
    type Data = Greeting;

    const HAS_SUBMIT: bool = true;

    fn title() -> halogen::i18n::Label {
        "Greetings".into()
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<Greeting>) -> Form<Greeting> {
        form.components((
            TextInput::new(Greeting::name).after_state_updated(greet),
            TextInput::new(Greeting::message),
        ))
    }

    async fn submit(_user: &User, _data: Greeting) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }

    async fn authorize_submit(user: &User) -> laravel::Result<Access> {
        Ok(match user.id == USER.id {
            true => Access::allow(),
            false => Access::deny("Only the page's owner greets."),
        })
    }
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .page::<Usage>()
        .page::<Greetings>()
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

#[laravel::test(app = create)]
async fn a_page_has_its_users_heading_its_widgets_and_its_table(app: Application) {
    assert_eq!(Usage::url().unwrap(), "http://localhost/admin/usage");
    let page = app
        .halogen()
        .page::<Usage>()
        .acting_as(&USER)
        .await
        .assert_ok()
        .assert_halogen();
    page.component("Halogen/Pages/Show")
        .equals("page.title", "Usage of user 7")
        .equals("page.subheading", "Since the start of the month")
        .equals("headerWidgets.0.name", "figures")
        .equals("footerWidgets.0.name", "totals")
        .equals("table.records.total", 3)
        .equals("table.records.data.0.url", "/a")
        .equals("table.records.data.1.url", "/b");
}

#[laravel::test(app = create)]
async fn the_pages_table_reads_its_own_query(app: Application) {
    let page = app
        .get("/admin/usage?table[page]=2")
        .acting_as(&USER)
        .await
        .assert_ok()
        .assert_halogen();
    page.component("Halogen/Pages/Show")
        .equals("table.records.current_page", 2)
        .equals("table.records.data.0.url", "/c");
}

#[laravel::test(app = create)]
async fn a_live_field_of_the_pages_form_fills_another(app: Application) {
    let change = |field: &str| json!({ "field": field, "state": { "name": "Ada", "message": null } });
    app.post("/admin/greetings/form-state")
        .json(change("name"))
        .acting_as(&USER)
        .await
        .assert_ok()
        .assert_exact_json(json!({ "state": { "message": "Hello, Ada" } }));
    // A field without `after_state_updated` changes nothing on the server.
    app.post("/admin/greetings/form-state")
        .json(change("message"))
        .acting_as(&USER)
        .await
        .assert_not_found();
    // A user who may open the page but not submit it sees the form read-only, and changes none of it.
    app.post("/admin/greetings/form-state")
        .json(change("name"))
        .acting_as(&User { id: 8 })
        .await
        .assert_forbidden();
}

#[test]
fn the_boot_refuses_a_table_that_claims_more_than_its_source() {
    let panel = Panel::new(any_user::<User>).renderer::<Fixture>().page::<Unsorted>();
    let panic = catch_unwind(AssertUnwindSafe(|| assert_panel_boots(&panel))).expect_err("the panel boots");
    let report = panic.downcast::<String>().expect("the report");
    assert!(report.contains("`clicks`"), "{report}");
}

#[test]
fn a_page_with_a_table_of_its_source_boots() {
    assert_panel_boots(&panel());
}

#[test]
fn a_derived_input_describes_its_fields() {
    assert_eq!(
        Greeting::json_schema().to_value(),
        json!({
            "type": "object",
            "properties": {
                "name": { "type": "string" },
                "message": { "type": ["string", "null"] },
            },
            "required": ["name"],
            "additionalProperties": false,
        })
    );
}
