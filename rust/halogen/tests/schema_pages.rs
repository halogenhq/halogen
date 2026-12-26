//! The same schema pages in two panels. Usage has a heading, widgets and a paginated table,
//! with its own slug and navigation in each panel. Greetings has a live field and a header
//! action that only the contributors' panel registers. Newsletter lists a resource's records under
//! it, for a user who may list them, which no page of the reference app does.

use halogen::action::{PageAction, PageActions};
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, FormState, Select, TextInput};
use halogen::store::{Capability, RecordStore};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::AssertableHalogenPage;
use halogen::testing::prelude::*;
use halogen::widgets::{Context, StatsOverviewWidget, TableWidget, Widget, Widgets};
use halogen::{
    Action, ActionDefinition, ActionResult, Icon, Input, Page, PageTable, Panel, PanelPage, Row, any_user, is_panel,
};
use laravel::auth::{Access, policy};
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

    fn title() -> halogen::i18n::Label {
        "Usage".into()
    }
}

impl Page for Usage {
    type Data = ();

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

/// A release note whose form has a field named `version`, beside the page's own version.
#[derive(Input, Serialize, Deserialize)]
pub struct Release {
    version: String,
}

#[halogen::page(policy = MessagePolicy::view_spam_score, user = User)]
impl Page for ReleasePage {
    fn components(form: Form<Release>) -> Form<Release> {
        form.components((TextInput::new(Release::version),))
    }

    async fn version(_user: &User) -> laravel::Result<Option<String>> {
        Ok(Some("7".to_owned()))
    }

    async fn submit(_user: &User, _release: Release) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

/// A page whose table sorts by a field that its source doesn't sort by, and expands its rows.
struct Overclaimed;

impl PanelPage for Overclaimed {
    type User = User;
    const SLUG: &'static str = "overclaimed";

    fn title() -> halogen::i18n::Label {
        "Overclaimed".into()
    }
}

impl Page for Overclaimed {
    type Data = ();

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn table() -> Option<PageTable<User>> {
        Some(PageTable::source(
            Report,
            Table::new()
                .columns((TextColumn::new(CrawlError::clicks).sortable(),))
                .expand(Infolist::new().components((TextEntry::new(CrawlError::url),))),
        ))
    }
}

/// A message that a stranger sent to the site's contact form, which keeps it elsewhere.
#[derive(Serialize, Row)]
struct Message {
    #[row(key)]
    id: i64,
    sender: String,
    body: String,
    signature: String,
    spam_score: i64,
    ip: String,
}

struct Inbox;

impl TableSource<User> for Inbox {
    type Row = Message;

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Message>> {
        Ok(SourcePage {
            rows: vec![Message {
                id: 1,
                sender: "mallory".to_owned(),
                body: "<p>Hi</p><script>steal()</script><img src=x onerror=\"steal()\">".to_owned(),
                signature: "**Mallory** <img src=x onerror=\"steal()\">".to_owned(),
                spam_score: 93,
                ip: "203.0.113.7".to_owned(),
            }],
            total: None,
        })
    }
}

struct MessagePolicy;

#[policy]
impl MessagePolicy {
    pub fn view_spam_score(user: &User) -> bool {
        user.id == USER.id
    }
}

/// A page that every user opens, over the messages.
struct Messages;

impl PanelPage for Messages {
    type User = User;
    const SLUG: &'static str = "messages";

    fn title() -> halogen::i18n::Label {
        "Messages".into()
    }
}

impl Page for Messages {
    type Data = ();

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn table() -> Option<PageTable<User>> {
        Some(PageTable::source(
            Inbox,
            Table::new()
                .columns((
                    TextColumn::new(Message::sender).icon_with(|_: &Message| Some(Icon::Mail)),
                    TextColumn::new(Message::body).html(),
                    TextColumn::new(Message::signature).markdown(),
                    TextColumn::new(Message::spam_score).visible_for(MessagePolicy::view_spam_score),
                    TextColumn::computed("initial", |message: &Message| message.sender[..1].to_uppercase()),
                ))
                .without_pagination(),
        ))
    }
}

/// A subscriber to the newsletter.
#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Subscriber {
    #[row(key)]
    email: String,
}

/// The newsletter's two subscribers.
pub struct Subscribers;

impl Subscribers {
    fn all() -> Vec<Subscriber> {
        ["ann@example.com", "bao@example.com"]
            .map(|email| Subscriber {
                email: email.to_owned(),
            })
            .to_vec()
    }
}

impl TableSource<User> for Subscribers {
    type Row = Subscriber;

    const SORTABLE: &'static [&'static str] = &["email"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Subscriber>> {
        Ok(SourcePage {
            rows: Self::all(),
            total: Some(2),
        })
    }
}

impl RecordStore<User> for Subscribers {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Subscriber>> {
        Ok(Self::all().into_iter().find(|subscriber| subscriber.email == key))
    }
}

/// Only `USER` may list the subscribers.
pub struct SubscriberPolicy;

impl SubscriberPolicy {
    pub fn view_any(user: &User) -> bool {
        user.id == USER.id
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _subscriber: &Subscriber) -> bool {
        false
    }

    pub fn delete(_user: &User, _subscriber: &Subscriber) -> bool {
        false
    }
}

#[halogen::resource(
    store = Subscribers,
    policy = SubscriberPolicy,
    user = User,
    slug = "subscribers",
    without_create_page,
    without_edit_page
)]
impl halogen::StoreHooks for SubscriberResource {
    fn form(form: Form<Subscriber>) -> Form<Subscriber> {
        form.components((TextInput::new(Subscriber::email),))
    }

    fn table(table: Table<Subscriber>) -> Table<Subscriber> {
        table.columns((TextColumn::new(Subscriber::email),))
    }
}

/// A page that every user opens, with the subscribers under it for a user who may list them.
struct Newsletter;

impl PanelPage for Newsletter {
    type User = User;
    const SLUG: &'static str = "newsletter";

    fn title() -> halogen::i18n::Label {
        "Newsletter".into()
    }
}

impl Page for Newsletter {
    type Data = ();

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn table() -> Option<PageTable<User>> {
        Some(PageTable::resource(TableWidget::<SubscriberResource>::new()))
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

    fn title() -> halogen::i18n::Label {
        "Greetings".into()
    }
}

impl Page for Greetings {
    type Data = Greeting;

    const HAS_SUBMIT: bool = true;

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
        Ok(if user.id == USER.id {
            Access::allow()
        } else {
            Access::deny("Only the page's owner greets.")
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

/// Where a call takes place.
#[derive(Input, Serialize, Deserialize)]
struct Call {
    timezone: String,
}

/// A page that mounts nothing, whose select starts on a zone that only its own function names.
struct Calls;

impl PanelPage for Calls {
    type User = User;
    const SLUG: &'static str = "calls";

    fn title() -> halogen::i18n::Label {
        "Calls".into()
    }
}

impl Page for Calls {
    type Data = Call;

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<Call>) -> Form<Call> {
        form.components((Select::new(Call::timezone)
            .search_results_with(|_search| async { Ok([("Asia/Ho_Chi_Minh", "Ho Chi Minh City")]) })
            .option_label_with(|_zone: String| async { Ok(Some("Ho Chi Minh City")) })
            .default("Asia/Ho_Chi_Minh"),))
    }
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .page::<Usage>()
        .page::<Greetings>()
        .page::<Messages>()
        .page::<Calls>()
        .resource::<SubscriberResource>()
        .page::<Newsletter>()
}

fn create() -> Application {
    support::configure(panel())
        .with_services(|app| {
            app.instance(Subscribers);
        })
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
async fn a_page_that_mounts_nothing_labels_its_defaults(app: Application) {
    app.halogen()
        .page::<Calls>()
        .acting_as(&USER)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("optionLabels.timezone", "Ho Chi Minh City");
}

#[laravel::test(app = create)]
async fn a_pages_resource_table_shows_to_a_user_who_may_list_the_resource_alone(app: Application) {
    app.halogen()
        .page::<Newsletter>()
        .acting_as(&USER)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("table.resource.slug", "subscribers")
        .has_count("table.records.data", 2);
    app.halogen()
        .page::<Newsletter>()
        .acting_as(&support::WRITER)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("page.title", "Newsletter")
        .missing("table");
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
async fn a_source_tables_html_is_sanitized(app: Application) {
    let page = app
        .get("/admin/messages")
        .acting_as(&USER)
        .await
        .assert_ok()
        .assert_halogen();
    let row = page.prop("table.records.data.0").expect("the message");
    let (body, signature) = (row["body"].as_str().unwrap(), row["signature"].as_str().unwrap());
    assert!(body.contains("<p>Hi</p>"), "{body}");
    assert!(signature.contains("<strong>Mallory</strong>"), "{signature}");
    for html in [body, signature] {
        assert!(!html.contains("<script") && !html.contains("onerror"), "{html}");
    }
}

#[laravel::test(app = create)]
async fn a_source_tables_row_holds_what_its_user_may_see_alone(app: Application) {
    let message = async |user: &User| {
        let page = app
            .get("/admin/messages")
            .acting_as(user)
            .await
            .assert_ok()
            .assert_halogen();
        let columns = page.prop("table.resource.table.columns").expect("the columns");
        let shown = columns.as_array().unwrap().iter().map(|column| column["name"].clone());
        (
            Value::Array(shown.collect()),
            page.prop("table.records.data.0").expect("the message").clone(),
        )
    };
    let keys = |row: &Value| row.as_object().unwrap().keys().cloned().collect::<Vec<_>>();

    let (columns, row) = message(&User::new(8, "Bob")).await;
    for hidden in ["spam_score", "ip"] {
        assert!(row.get(hidden).is_none(), "{hidden} is among {:?}", keys(&row));
    }
    assert_eq!(row["id"], json!(1));
    assert_eq!(columns, json!(["sender", "body", "signature", "initial"]));

    let (columns, row) = message(&USER).await;
    assert_eq!(columns, json!(["sender", "body", "signature", "spam_score", "initial"]));
    assert_eq!((&row["spam_score"], &row["initial"]), (&json!(93), &json!("M")));
    assert_eq!(row["$cells"]["sender"]["icon"], json!("mail"));
    assert!(row.get("ip").is_none(), "no column shows the address: {:?}", keys(&row));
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
fn the_boot_refuses_a_version_beside_a_field_of_that_name() {
    let panel = Panel::new(any_user::<User>).renderer::<Fixture>().page::<ReleasePage>();
    let report = boot_report(&panel);
    assert!(
        report
            .contains("has a `version`, which its form sends under the name of its field `version`: rename the field"),
        "{report}"
    );
}

#[test]
fn the_boot_refuses_a_table_that_claims_more_than_its_source() {
    let panel = Panel::new(any_user::<User>).renderer::<Fixture>().page::<Overclaimed>();
    let report = boot_report(&panel);
    assert!(report.contains("`clicks`"), "{report}");
    assert!(report.contains("expands its rows"), "{report}");
}
