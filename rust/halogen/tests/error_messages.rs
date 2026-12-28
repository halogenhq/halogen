//! What a user reads of an error, on a stock in memory whose every write fails: a toast and the HTTP
//! API tell what the error's author wrote for them, without the context that a developer added, and
//! nothing of a server's error. The MCP server's and a failed row's are unit tests of their modules.

use halogen::action::{Actions, BulkActions, DeleteAction, PageAction, PageActions, PanelAction, QueuedRun};
use halogen::ai::Scope;
use halogen::api::Api;
use halogen::form::{Form, FormData, TextInput};
use halogen::macro_support::run_chunk;
use halogen::store::{Capability, RecordStore, Stored};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::{
    Action, ActionDefinition, ActionResult, BulkCollectionAction, MenuItem, Notification, Page, Panel, PanelPage, Row,
    Status, any_user,
};
use laravel::auth::Access;
use laravel::inertia::{self, props};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

pub mod support;

use support::access_tokens::AccessTokens;
use support::renderer::Fixture;
use support::{EDITOR, User};

/// A client error whose message is the user's and whose context is the developer's, or a server's error.
fn failure(key: &str) -> laravel::Error {
    if key == "broken" {
        return laravel::Error::msg("the stock_levels table is locked");
    }
    laravel::abort_with(409, "Sold out").context("reserving stock for order 42")
}

#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Product {
    #[row(key)]
    name: String,
}

#[derive(Default)]
pub struct Stock;

impl TableSource<User> for Stock {
    type Row = Product;

    const SORTABLE: &'static [&'static str] = &["name"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Product>> {
        let rows = ["tea", "broken"].map(|name| Product { name: name.to_owned() });
        Ok(SourcePage {
            rows: rows.into(),
            total: Some(2),
        })
    }
}

impl RecordStore<User> for Stock {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Update, Capability::Delete];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Product>> {
        Ok(Some(Product { name: key.to_owned() }))
    }

    async fn update(
        &self,
        key: &str,
        _version: Option<&str>,
        _data: FormData<Product>,
        _user: &User,
    ) -> laravel::Result<Stored<Product>> {
        Err(failure(key))
    }

    async fn delete(&self, key: &str, _user: &User) -> laravel::Result<()> {
        Err(failure(key))
    }
}

pub struct StockPolicy;

impl StockPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _product: &Product) -> bool {
        true
    }

    pub fn delete(_user: &User, _product: &Product) -> bool {
        true
    }
}

#[halogen::resource(
    store = Stock,
    policy = StockPolicy,
    user = User,
    slug = "stock",
    without_create_page
)]
impl halogen::StoreHooks for StockResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Reserve>().add::<DeleteAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add_collection::<ReserveTogether>()
    }
}

#[derive(Action)]
pub struct Reserve;

impl Action for Reserve {
    type Model = Product;
    type User = User;
    type Input = ();

    async fn authorize(_user: &User, _product: &Product) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(product: &mut Product, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Err(failure(&product.name))
    }
}

#[derive(Action)]
pub struct ReserveTogether;

impl BulkCollectionAction for ReserveTogether {
    type Model = Product;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Product, ()>) -> ActionDefinition<Product, ()> {
        definition.label("Reserve together")
    }

    async fn authorize(_user: &User, _product: &Product) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(products: &mut [Product], _user: &User, _input: &()) -> laravel::Result<ActionResult> {
        Err(failure(&products[0].name))
    }
}

/// The stock's own page, whose header counts it, which the API runs too.
struct CountPage;

impl PanelPage for CountPage {
    type User = User;
    const SLUG: &'static str = "count";

    fn title() -> halogen::i18n::Label {
        "Count".into()
    }
}

impl Page for CountPage {
    type Data = ();

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<CountStock>().add::<CountBrokenStock>()
    }
}

#[derive(Action)]
struct CountStock;

impl PageAction<CountPage> for CountStock {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Err(failure("tea"))
    }
}

#[derive(Action)]
struct CountBrokenStock;

impl PageAction<CountPage> for CountBrokenStock {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Err(failure("broken"))
    }
}

#[derive(Action)]
struct HoldMyOrder;

impl PanelAction<User> for HoldMyOrder {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Err(failure("tea"))
    }
}

fn in_production() -> Application {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<StockResource>()
        .page::<CountPage>()
        .user_menu_items([MenuItem::action::<HoldMyOrder>()])
        .access_tokens::<AccessTokens>()
        .api(Api::new().action::<CountStock>().action::<CountBrokenStock>());
    support::configure(panel)
        .with_services(|app| {
            app.instance(Stock);
        })
        .with_env("APP_DEBUG", "false")
        .create()
}

fn assert_sold_out(page: &TestResponse) {
    page.assert_halogen()
        .assert_notification(Notification::new("Sold out").status(Status::Danger));
}

#[laravel::test(app = in_production)]
async fn a_toast_tells_what_the_errors_author_wrote_for_the_user(app: Application) {
    let panel = app.halogen::<User>();
    let runs = [
        ("a row's action", panel.call_action::<StockResource, Reserve>("tea", ())),
        (
            "a save",
            panel.update_raw::<StockResource>("tea", json!({ "name": "tea" })),
        ),
        ("a delete", panel.call_action::<StockResource, DeleteAction>("tea", ())),
        ("a page's action", panel.call_page_action::<CountPage, CountStock>(())),
        (
            "the user menu's action",
            app.post("/admin/user-menu/actions/hold-my-order").json(json!({})),
        ),
    ];
    for (name, run) in runs {
        println!("{name}");
        let page = run.acting_as(&EDITOR).from("/admin/stock").follow_redirects().await;
        assert_sold_out(&page);
    }
}

#[laravel::test(app = in_production)]
async fn a_bulk_runs_toast_gives_the_reason_that_the_errors_author_wrote_for_the_user(app: Application) {
    let page = app
        .halogen()
        .call_bulk_collection_action::<StockResource, ReserveTogether>(["tea"], ())
        .acting_as(&EDITOR)
        .from("/admin/stock")
        .follow_redirects()
        .await;
    let text = page.text();
    assert!(text.contains("Sold out"), "{text}");
    assert!(!text.contains("order 42"), "{text}");
}

#[laravel::test(app = in_production)]
async fn the_api_tells_what_the_errors_author_wrote_for_the_user(app: Application) {
    let panel = app.halogen::<User>();
    let api = panel.api(&EDITOR).scopes([Scope::Actions]);
    let refused = api.action::<CountStock>(json!({})).await;
    refused.assert_problem_status(409);
    assert_eq!(refused.json()["detail"], "Sold out");

    let failed = api.action::<CountBrokenStock>(json!({})).await;
    failed.assert_problem_status(500);
    assert_eq!(failed.json().get("detail"), None, "the title says as much");
}

#[laravel::test(app = in_production)]
async fn a_servers_error_tells_the_user_nothing_of_itself(app: Application) {
    let panel = app.halogen::<User>();
    for run in [
        panel.update_raw::<StockResource>("broken", json!({ "name": "broken" })),
        panel.call_action::<StockResource, DeleteAction>("broken", ()),
        panel.call_action::<StockResource, Reserve>("broken", ()),
        panel.call_bulk_collection_action::<StockResource, ReserveTogether>(["broken"], ()),
        panel.call_page_action::<CountPage, CountBrokenStock>(()),
    ] {
        let page = run.acting_as(&EDITOR).from("/admin/stock").follow_redirects().await;
        let text = page.text();
        assert!(!text.contains("stock_levels"), "{text}");
    }
}

#[laravel::test(app = in_production)]
async fn a_failed_saves_toast_has_the_id_of_its_request(app: Application) {
    let panel = app.halogen::<User>();
    for (key, id) in [("broken", json!("edge-1")), ("tea", Value::Null)] {
        let page = panel
            .update_raw::<StockResource>(key, json!({ "name": key }))
            .header("x-request-id", "edge-1")
            .acting_as(&EDITOR)
            .from("/admin/stock")
            .follow_redirects()
            .await;
        assert_eq!(
            json!(page.assert_inertia().page())["flash"]["toasts"][0]["requestId"],
            id,
            "{key}"
        );
        if key == "broken" {
            page.assert_halogen().assert_notification(
                Notification::new("Something went wrong, so nothing was saved. Try again.").status(Status::Danger),
            );
        }
    }
}

async fn broken() -> laravel::Result<&'static str> {
    Err(failure("broken"))
}

async fn panics() -> laravel::Result<&'static str> {
    panic!("the stock_levels table is locked")
}

async fn late() -> laravel::Result<inertia::Page> {
    Ok(inertia::render(
        "Late",
        props! { figures => inertia::lazy(async || Err::<i64, _>(failure("broken"))) },
    ))
}

async fn gone() -> laravel::Result<&'static str> {
    Err(laravel::abort(410))
}

fn failing_routes() -> Application {
    let panel = Panel::new(any_user::<User>).renderer::<Fixture>().routes(|route| {
        route.get("/broken", broken);
        route.get("/panics", panics);
        route.get("/late", late);
        route.get("/gone", gone);
    });
    support::configure(panel).with_env("APP_DEBUG", "false").create()
}

#[laravel::test(app = failing_routes)]
async fn an_error_page_has_the_id_of_a_request_that_the_server_failed(app: Application) {
    for (path, status, id) in [
        ("/admin/broken", 500, Some("edge-1")),
        ("/admin/panics", 500, Some("edge-1")),
        ("/admin/late", 500, Some("edge-1")),
        ("/admin/gone", 410, None),
    ] {
        println!("{path}");
        let page = app.get(path).header("x-request-id", "edge-1").await;
        page.assert_status(status);
        let page = page.assert_inertia();
        assert_eq!(page.page().props.get("requestId"), id.map(Value::from).as_ref());
    }
}

#[laravel::test(app = in_production)]
async fn a_queued_run_keeps_what_the_errors_author_wrote_for_the_user(_app: Application) -> laravel::Result<()> {
    let run: QueuedRun = serde_json::from_value(json!({
        "id": "run", "resource": "stock", "action": "reserve", "label": "Reserve", "owner": EDITOR.id.to_string(),
        "kind": { "Record": { "version": null } }, "keys": ["tea"], "versions": {}, "input": {}, "chunk": 1,
    }))?;
    run_chunk(&EDITOR, &run, 0).await?;
    let outcomes: Value = laravel::cache::get("halogen.queued-run.run.0")
        .await?
        .expect("the run's outcomes");
    assert_eq!(outcomes["records"][0]["reason"], "Sold out");
    assert_eq!(outcomes["toast"]["title"], "Sold out");
    Ok(())
}
