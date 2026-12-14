//! The same schema pages in two panels. Usage has a heading, widgets and a paginated table,
//! with its own slug and navigation in each panel. Greetings has a live field and a header
//! action that only the contributors' panel registers.

use halogen::action::{PageAction, PageActions};
use halogen::form::{Form, FormState, TextInput};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::widgets::{Context, StatsOverviewWidget, Widget, Widgets};
use halogen::{
    Action, ActionDefinition, ActionResult, Input, Page, PageTable, Panel, PanelPage, Row, any_user, is_panel,
};
use laravel::auth::Access;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub mod support;

use support::renderer::Fixture;
use support::{User, Write, boot_report};

const USER: User = User::new(7, "Ada");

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

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(if user.id == USER.id {
            Access::allow()
        } else {
            Access::deny("Only the owner reads the report.")
        })
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn heading(user: &User, _data: Option<&()>) -> String {
        if is_panel::<Write>() {
            return "Your report".to_owned();
        }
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

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.in_panel::<Write>(|actions| actions.add_with::<SendGreeting>(|action| action.label("Send greeting")))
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

#[derive(Action)]
struct SendGreeting;

impl PageAction<Greetings> for SendGreeting {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Send")
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Sent."))
    }
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .page::<Usage>()
        .page::<Greetings>()
}

fn create() -> Application {
    support::configure(panel())
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .id::<Write>()
                    .path("/write")
                    .renderer::<Fixture>()
                    .page::<Greetings>()
                    .page_with::<Usage>(|page| page.slug("report").navigation_label("Report").navigation_sort(1)),
            );
        })
        .create()
}

/// The labels of the items of the page's sidebar.
fn navigation(page: &AssertableHalogenPage) -> Vec<String> {
    page.prop("panel.navigation")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .flat_map(|group| group["items"].as_array().into_iter().flatten())
        .filter_map(|item| Some(item["label"].as_str()?.to_owned()))
        .collect()
}

#[laravel::test(app = create)]
async fn a_shared_page_uses_each_panels_registration_and_access_check(app: Application) {
    assert_eq!(Usage::url_in::<Write>().unwrap(), "http://localhost/write/report");
    let page = app
        .get("/write/report")
        .acting_as(&USER)
        .await
        .assert_ok()
        .assert_halogen();
    page.schema_page_at::<Usage>("report")
        .equals("page.title", "Your report");
    let items = navigation(&page);
    assert!(items.contains(&"Report".to_owned()), "{items:?}");
    assert!(!items.contains(&"Usage".to_owned()), "{items:?}");
    app.get("/write/usage").acting_as(&USER).await.assert_not_found();
    for url in ["/admin/usage", "/write/report"] {
        app.get(url).acting_as(&support::WRITER).await.assert_forbidden();
    }
}

#[laravel::test(app = create)]
async fn only_the_panel_that_adds_a_page_action_can_run_it(app: Application) {
    let write = app.halogen().panel::<Write>();
    write
        .page::<Greetings>()
        .acting_as(&USER)
        .await
        .assert_ok()
        .assert_halogen()
        .has_count("page.headerActions", 1)
        .assert_page_action_visible::<SendGreeting>()
        .assert_action_has_label::<SendGreeting>("Send greeting");
    let page = app
        .halogen()
        .page::<Greetings>()
        .acting_as(&USER)
        .await
        .assert_ok()
        .assert_halogen();
    page.assert_page_action_hidden::<SendGreeting>();
    assert!(
        page.prop("page.headerActions")
            .is_none_or(|actions| actions == &json!([]))
    );
    write
        .call_page_action::<Greetings, SendGreeting>(())
        .acting_as(&USER)
        .await
        .assert_redirect();
    app.halogen()
        .call_page_action::<Greetings, SendGreeting>(())
        .acting_as(&USER)
        .await
        .assert_not_found();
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
    assert!(navigation(&page).contains(&"Usage".to_owned()));
    page.schema_page::<Usage>()
        .component("Halogen/Pages/Show")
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
        .acting_as(&User::new(8, "Bob"))
        .await
        .assert_forbidden();
}

#[test]
fn the_boot_refuses_a_table_that_claims_more_than_its_source() {
    let panel = Panel::new(any_user::<User>).renderer::<Fixture>().page::<Unsorted>();
    let report = boot_report(&panel);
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
