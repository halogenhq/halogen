//! The panel's HTTP API and a panel without UI (P59 T59.1, T59.5), on a resource whose records no
//! test reads and an in-memory table of personal access tokens: what the panel serves without pages,
//! its problems, its limits, the boot's refusals, its OpenAPI document, validated as OpenAPI 3.1, and
//! the tokens that a panel with no MCP server gives for its API.
//! The challenge to a script without a credential is the HTTP case `api/unauthenticated.json`.

use halogen::action::{ActionDefinition, PageAction, PageActions, PanelAction};
use halogen::ai::{Mcp, Scope};
use halogen::api::{Api, ApiAccess};
use halogen::assistant::Assistant;
use halogen::events::{AuthorizationDenied, Origin};
use halogen::form::{FileUpload, Form, Operation, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{assert_panel_boots, assert_security_event};
use halogen::{Action, ActionResult, Input, Page, Panel, PanelPage, any_user};
use jsonschema::{Draft, Registry};
use laravel::auth::Access;
use laravel::model::{BelongsTo, model};
use laravel::rate_limit::Limit;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub mod support;

use support::access_tokens::AccessTokens;
use support::renderer::Fixture;
use support::{EDITOR, User, WRITER, boot_report};

/// A book of the catalog, which no test reads from a database.
#[model]
pub struct Book {
    pub id: i64,
    pub isbn: String,
    pub title: String,
    pub cover: Option<String>,
}

/// A publisher's leaflet of a book.
#[model]
pub struct Leaflet {
    pub id: i64,
    pub book_id: i64,
    pub title: String,
    #[belongs_to]
    pub book: BelongsTo<Book>,
}

pub struct BookPolicy;

impl BookPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _book: &Book) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _book: &Book) -> bool {
        false
    }

    pub fn delete(_user: &User, _book: &Book) -> bool {
        false
    }
}

#[halogen::resource(model = Book, policy = BookPolicy, user = User)]
impl halogen::ResourceHooks for BookResource {
    fn form(form: Form<Book>) -> Form<Book> {
        form.components((
            TextInput::new(Book::isbn).required(),
            TextInput::new(Book::title).required().max_length(200),
            FileUpload::new(Book::cover).disk("local"),
        ))
    }

    fn table(table: Table<Book>) -> Table<Book> {
        table.columns((TextColumn::new(Book::title),))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().create().update().description("The catalog's books.")
    }
}

/// The catalog's search, whose slug the API's own path takes.
#[halogen::resource(model = Book, policy = BookPolicy, user = User, slug = "search")]
impl halogen::ResourceHooks for SearchResource {
    fn form(form: Form<Book>) -> Form<Book> {
        form.components((TextInput::new(Book::title),))
    }

    fn table(table: Table<Book>) -> Table<Book> {
        table.columns((TextColumn::new(Book::title),))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }
}

pub struct LeafletPolicy;

impl LeafletPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _leaflet: &Leaflet) -> bool {
        false
    }

    pub fn delete(_user: &User, _leaflet: &Leaflet) -> bool {
        false
    }
}

/// The leaflets, whose slug the files of a book take.
#[halogen::resource(
    model = Leaflet,
    policy = LeafletPolicy,
    user = User,
    slug = "files",
    parent = BookResource,
    parent_relationship = Leaflet::book
)]
impl halogen::ResourceHooks for LeafletResource {
    fn form(form: Form<Leaflet>) -> Form<Leaflet> {
        form.components((TextInput::new(Leaflet::title),))
    }

    fn table(table: Table<Leaflet>) -> Table<Leaflet> {
        table.columns((TextColumn::new(Leaflet::title),))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }
}

/// The desk's page, whose header reindexes the catalog.
struct DeskPage;

impl PanelPage for DeskPage {
    type User = User;
    const SLUG: &'static str = "desk";

    fn title() -> halogen::i18n::Label {
        "Desk".into()
    }
}

impl Page for DeskPage {
    type Data = ();

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<Reindex>()
    }
}

#[derive(Input, Serialize, Deserialize)]
struct ReindexInput {
    shelf: String,
}

/// Rebuilds the catalog's index of one shelf, which the desk's script runs at night.
#[derive(Action)]
struct Reindex;

impl PageAction<DeskPage> for Reindex {
    type Input = ReindexInput;

    fn definition(definition: ActionDefinition<(), ReindexInput>) -> ActionDefinition<(), ReindexInput> {
        definition
            .label("Reindex")
            .schema((TextInput::new(ReindexInput::shelf).required(),))
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, input: ReindexInput) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Reindexed.").data(json!({ "shelf": input.shelf, "books": 1 })))
    }
}

/// Takes stock of one shelf, which no page shows. Only an editor runs it, twice a minute.
#[derive(Action)]
struct TakeStock;

impl PanelAction<User> for TakeStock {
    type Input = ReindexInput;

    fn definition(definition: ActionDefinition<(), ReindexInput>) -> ActionDefinition<(), ReindexInput> {
        definition
            .rate_limit(Limit::per_minute(2))
            .schema((TextInput::new(ReindexInput::shelf).required().max_length(3),))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok((user.id == EDITOR.id).into())
    }

    async fn handle(user: &User, input: ReindexInput) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Counted.").data(json!({ "shelf": input.shelf, "by": user.id })))
    }
}

/// Empties the catalog, behind the editor's password.
#[derive(Action)]
struct EmptyCatalog;

impl PanelAction<User> for EmptyCatalog {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.requires_password_confirmation()
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        panic!("no program gives the password");
    }
}

#[derive(Input, Serialize, Deserialize)]
struct LendBookInput {
    book_id: i64,
}

/// Lends a book, chosen among those that the books' resource offers.
#[derive(Action)]
struct LendBook;

impl PanelAction<User> for LendBook {
    type Input = LendBookInput;

    fn definition(definition: ActionDefinition<(), LendBookInput>) -> ActionDefinition<(), LendBookInput> {
        definition.schema((Select::relationship(LendBookInput::book_id, Book::title).required(),))
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: LendBookInput) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

/// A panel without pages whose API runs actions of its own.
fn api_with_actions() -> Panel<User> {
    Panel::new(any_user::<User>)
        .without_ui()
        .resource::<BookResource>()
        .access_tokens::<AccessTokens>()
        .action::<TakeStock>()
        .action::<EmptyCatalog>()
        .api(Api::new().action::<TakeStock>().action::<EmptyCatalog>())
}

fn api_with_actions_app() -> Application {
    support::create(api_with_actions())
}

/// A panel without pages that serves its API alone.
fn api_only() -> Panel<User> {
    Panel::new(any_user::<User>)
        .without_ui()
        .resource::<BookResource>()
        .access_tokens::<AccessTokens>()
        .api(Api::new().rate_limit(Limit::per_minute(3)))
}

/// A panel with pages and an API beside them, which runs the desk's reindex.
fn beside_pages() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<BookResource>()
        .page::<DeskPage>()
        .access_tokens::<AccessTokens>()
        .api(Api::new().action::<Reindex>())
}

/// A panel whose users each make more calls of its API than one network makes by default.
fn api_for_a_sync_app() -> Application {
    support::create(
        api_only()
            .api(Api::new().rate_limit(Limit::per_minute(610)))
            .mcp(Mcp::new()),
    )
}

fn api_only_app() -> Application {
    support::create(api_only())
}

/// The API alone, for users who read Vietnamese.
fn api_in_vietnamese_app() -> Application {
    support::create(
        api_only()
            .translations("vi", r#"{ "validation.attributes.title": "Tiêu đề" }"#)
            .locale_with(|_, _: Option<&User>| Some("vi".to_owned())),
    )
}

fn beside_pages_app() -> Application {
    support::create(beside_pages())
}

#[test]
fn a_panel_without_ui_boots_with_its_mcp_server_alone() {
    assert_panel_boots(
        &Panel::new(any_user::<User>)
            .without_ui()
            .resource::<BookResource>()
            .access_tokens::<AccessTokens>()
            .mcp(Mcp::new()),
    );
}

#[test]
fn a_panel_without_ui_that_serves_nothing_fails_to_boot() {
    let report = boot_report(&Panel::new(any_user::<User>).without_ui());
    assert!(
        report.contains("it has no UI and serves neither an API nor an MCP server"),
        "{report}"
    );
}

#[test]
fn a_panel_without_ui_refuses_what_only_a_browser_opens() {
    let report = boot_report(
        &api_only()
            .renderer::<Fixture>()
            .login::<halogen::accounts::PanelLogin<User>>()
            .navigation_item(halogen::NavigationItem::new("Catalog").url("/catalog")),
    );
    for problem in [
        "it has no UI, so no renderer draws it",
        "it has no UI, but has a login page",
        "it has no UI, but has a navigation",
    ] {
        assert!(report.contains(problem), "`{problem}` in {report}");
    }
}

#[test]
fn an_api_that_accepts_no_credential_fails_to_boot() {
    let panel = Panel::new(any_user::<User>).without_ui().api(Api::new());
    let report = boot_report(&panel);
    assert!(report.contains("its API accepts no credential"), "{report}");
}

#[test]
fn a_resource_that_the_api_s_own_path_shadows_fails_to_boot() {
    let report = boot_report(&api_only().resource::<SearchResource>());
    assert!(
        report.contains("the `search` resource opens to the API, whose own `/search` path would shadow it"),
        "{report}"
    );
}

#[test]
fn a_nested_resource_that_the_files_of_its_parent_shadow_fails_to_boot() {
    let report = boot_report(&api_only().resource::<LeafletResource>());
    assert!(
        report.contains(
            "the `files` resource opens to the API under `books`, whose records serve their files at `/files`"
        ),
        "{report}"
    );
}

#[test]
fn an_action_of_no_page_fails_to_boot() {
    let panel = api_only().api(Api::new().action::<Reindex>());
    let report = boot_report(&panel);
    assert!(
        report
            .contains("its API serves the action `reindex`, which no page of the panel runs and the panel doesn't add"),
        "{report}"
    );
}

#[test]
fn a_panel_s_action_that_nothing_opens_or_that_it_adds_twice_fails_to_boot() {
    let report = boot_report(&api_only().action::<TakeStock>());
    assert!(
        report
            .contains("it adds the action `take-stock`, which none of its API, its MCP server and its assistant opens"),
        "{report}"
    );
    let report = boot_report(&api_with_actions().action::<TakeStock>());
    assert!(report.contains("it adds the action `take-stock` twice"), "{report}");
}

#[test]
fn the_assistant_opens_a_panel_s_action_and_proposes_none_that_nothing_runs() {
    let report = boot_report(
        &api_only()
            .action::<TakeStock>()
            .assistant(Assistant::new().action::<TakeStock>().action::<Reindex>()),
    );
    assert!(!report.contains("it adds the action `take-stock`"), "{report}");
    assert!(
        report.contains(
            "its assistant proposes the action `reindex`, which no page of the panel runs and the panel doesn't add"
        ),
        "{report}"
    );
}

#[test]
fn an_assistant_refuses_limits_that_no_run_fits_and_a_share_of_screens_that_the_panel_keeps_none_of() {
    let report = boot_report(
        &api_only().assistant(
            Assistant::new()
                .max_steps(51)
                .daily_token_budget(0)
                .share_screens_for(BookPolicy::create),
        ),
    );
    for problem in [
        "its assistant takes 51 steps at most, and a run takes from 1 to 50",
        "its assistant's daily token budget is 0, which no message fits: raise it",
        "its assistant's `share_screens_for` shares the saved screens, and the panel keeps none",
    ] {
        assert!(report.contains(problem), "{report}");
    }
}

#[test]
fn a_panel_s_action_that_relates_to_a_model_without_a_resource_fails_to_boot() {
    let panel = Panel::new(any_user::<User>)
        .without_ui()
        .access_tokens::<AccessTokens>()
        .action::<LendBook>()
        .api(Api::new().action::<LendBook>());
    let report = boot_report(&panel);
    assert!(
        report.contains(
            "the panel's action `lend-book` relates its `book_id` to `Book`, which the panel has no resource for: take it out, run `laravel \
             make:halogen-resource Book` and put it back"
        ),
        "{report}"
    );
}

#[laravel::test(app = api_with_actions_app)]
async fn a_panel_without_ui_runs_its_own_action_for_whom_its_policy_allows(app: Application) -> laravel::Result<()> {
    let editor = app.halogen::<User>().api(&EDITOR).scopes([Scope::Actions]);
    editor
        .action::<TakeStock>(json!({ "input": { "shelf": "A12" } }))
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "shelf": "A12", "by": EDITOR.id } }));
    editor
        .action::<TakeStock>(json!({ "input": { "shelf": "A1234" } }))
        .await
        .assert_problem(422, "/input/shelf");
    // The two runs are its limit.
    editor
        .action::<TakeStock>(json!({ "input": { "shelf": "A12" } }))
        .await
        .assert_problem_status(429);

    app.halogen::<User>()
        .api(&WRITER)
        .scopes([Scope::Actions])
        .action::<TakeStock>(json!({ "input": { "shelf": "A12" } }))
        .await
        .assert_problem_status(403);
    app.halogen::<User>()
        .api(&EDITOR)
        .scopes([Scope::Read])
        .action::<TakeStock>(json!({ "input": { "shelf": "A12" } }))
        .await
        .assert_problem_status(403);
    Ok(())
}

#[laravel::test(app = api_with_actions_app)]
async fn an_action_behind_the_password_runs_for_no_program(app: Application) {
    app.halogen::<User>()
        .api(&EDITOR)
        .scopes([Scope::Actions])
        .action::<EmptyCatalog>(json!({}))
        .await
        .assert_problem_status(423);
}

#[laravel::test(app = api_only_app)]
async fn a_panel_without_ui_routes_no_page_login_or_asset(app: Application) {
    let uris: Vec<&str> = app.routes().iter().map(|route| route.uri.as_str()).collect();
    assert!(uris.contains(&"/admin/api/openapi.json"), "{uris:?}");
    assert!(
        uris.contains(&"/.well-known/oauth-protected-resource/admin/api"),
        "{uris:?}"
    );
    for uri in &uris {
        assert!(
            !uri.starts_with("/vendor/") && (!uri.starts_with("/admin") || uri.starts_with("/admin/api")),
            "a panel without UI routes `{uri}`"
        );
    }
    app.get("/admin/login").await.assert_status(404);
    app.get("/admin").await.assert_status(404);
}

#[laravel::test(app = api_only_app)]
async fn a_path_that_the_api_has_no_route_for_is_a_404_problem(app: Application) -> laravel::Result<()> {
    let token = app.halogen::<User>().access_token(&EDITOR).create().await?;
    for method in [laravel::http::Method::GET, laravel::http::Method::PUT] {
        app.request(method, "/admin/api/books/1/unknown/path")
            .token(&token)
            .await
            .assert_problem_status(404);
    }
    Ok(())
}

#[laravel::test(app = api_only_app)]
async fn a_user_over_their_limit_gets_a_429_problem(app: Application) {
    let api = app.halogen::<User>().api(&EDITOR);
    for _ in 0..3 {
        api.openapi().await.assert_ok();
    }
    let refused = api.openapi().await;
    refused.assert_problem_status(429).assert_header_present("retry-after");
}

#[laravel::test(app = api_for_a_sync_app)]
async fn a_network_makes_as_many_calls_as_the_panel_gives_a_user(app: Application) {
    app.freeze_time();
    app.post("/admin/mcp")
        .await
        .assert_status(401)
        .assert_header("x-ratelimit-limit", "600");
    app.get("/admin/api/books")
        .await
        .assert_status(401)
        .assert_header("x-ratelimit-limit", "610");
    for _ in 1..610 {
        app.get("/admin/api/books").await.assert_status(401);
    }
    app.get("/admin/api/books").await.assert_status(429);
}

#[laravel::test(app = api_only_app)]
async fn a_network_makes_600_calls_where_a_user_makes_fewer(app: Application) {
    app.freeze_time();
    for _ in 0..600 {
        app.get("/admin/api/books")
            .await
            .assert_status(401)
            .assert_header("x-ratelimit-limit", "600");
    }
    app.get("/admin/api/books")
        .await
        .assert_status(429)
        .assert_header("retry-after", "1");
}

#[laravel::test(app = api_in_vietnamese_app)]
async fn the_openapi_document_reads_in_the_fallback_locale_whoever_asks_first(app: Application) {
    let document = app.halogen::<User>().api(&EDITOR).openapi().await.json().to_string();
    assert!(
        document.contains(r#""title":"Title""#) && !document.contains("Tiêu đề"),
        "every user shares the document, so its words are the fallback locale's: {document}"
    );
}

#[laravel::test(app = api_only_app)]
async fn the_openapi_document_names_the_applications_host_whichever_host_asks_first(
    app: Application,
) -> laravel::Result<()> {
    let token = app.halogen::<User>().access_token(&EDITOR).create().await?;
    for host in ["http://other.example.com", "http://localhost"] {
        app.get(format!("{host}/admin/api/openapi.json").as_str())
            .token(&token)
            .await
            .assert_ok()
            .assert_json_path("servers.0.url", "http://localhost/admin/api");
    }
    Ok(())
}

#[laravel::test(app = api_only_app)]
async fn the_openapi_document_is_openapi_3_1_of_what_the_api_opens(app: Application) {
    let api = app.halogen::<User>().api(&EDITOR).scopes([Scope::Read]);
    let response = api.openapi().await;
    response.assert_ok();
    let document = response.json();
    let validator = jsonschema::options()
        .with_draft(Draft::Draft202012)
        .with_registry(&openapi_registry())
        .offline()
        .build(&json!({ "$ref": "https://spec.openapis.org/oas/3.1/schema-base/2025-09-15" }))
        .expect("the OpenAPI 3.1 schema compiles");
    let errors: Vec<String> = validator
        .iter_errors(&document)
        .map(|error| format!("{} {error}", error.instance_path()))
        .collect();
    assert!(errors.is_empty(), "{errors:#?}\n{document:#}");
    assert_eq!(document["openapi"], "3.1.0");
    assert_eq!(document["servers"][0]["url"], "http://localhost/admin/api");
    let books = &document["paths"]["/books"];
    assert!(books["get"].is_object() && books["post"].is_object(), "{books:#}");
    assert!(
        document["paths"]["/books/{key}"]["delete"].is_null(),
        "the API opens no delete"
    );
    let file = &document["paths"]["/books/{key}/files/{file}"]["get"];
    assert_eq!(file["operationId"], "books.files.read");
    assert!(
        file["parameters"][1]["description"]
            .as_str()
            .unwrap()
            .contains("`cover`"),
        "{file:#}"
    );
    let written = &books["post"]["requestBody"]["content"]["application/json"]["schema"];
    let form =
        <BookResource as halogen::ResourceHooks>::form(Form::new()).json_schema(Operation::Create, &Default::default());
    assert_eq!(*written, form.to_value(), "the MCP server's write schema");
    let update = &document["paths"]["/books/{key}"]["patch"]["requestBody"]["content"]["application/json"]["schema"];
    assert!(
        update["required"].is_null(),
        "an update saves the fields it sends alone: {update:#}"
    );
    let update = jsonschema::validator_for(update).expect("the update's schema compiles");
    assert!(update.is_valid(&json!({ "title": "Dune" })), "a partial update");
    assert!(!update.is_valid(&json!({ "title": 1984 })), "a title of another type");
    let create = jsonschema::validator_for(written).expect("the create's schema compiles");
    assert!(
        !create.is_valid(&json!({ "title": "Dune" })),
        "a create without its ISBN"
    );
    assert_eq!(
        books["get"]["responses"]["401"],
        json!({ "$ref": "#/components/responses/Problem" })
    );
    let schemas = &document["components"]["schemas"];
    assert_eq!(
        books["get"]["responses"]["200"]["content"]["application/json"]["schema"],
        json!({ "allOf": [
            { "$ref": "#/components/schemas/RecordPage" },
            { "properties": { "data": { "items": { "$ref": "#/components/schemas/books.row" } } } },
        ] })
    );
    assert_eq!(schemas["books.row"]["properties"]["title"], json!({ "type": "string" }));
    assert!(
        schemas["books.row"]["properties"]["isbn"].is_null(),
        "the list shows no ISBN"
    );
    assert_eq!(
        schemas["books.record"]["properties"]["isbn"],
        json!({ "type": "string" }),
        "the View page shows the form's fields"
    );
    for reference in references(&document) {
        assert!(
            document.pointer(&reference[1..]).is_some(),
            "`{reference}` leads nowhere"
        );
    }
}

#[laravel::test(app = api_only_app)]
async fn the_openapi_command_writes_the_document_that_the_api_serves(app: Application) {
    let served = app.halogen::<User>().api(&EDITOR).openapi().await.json();
    let printed = app.command("halogen:openapi").await;
    printed.assert_successful();
    let printed: Value = serde_json::from_str(printed.output()).expect("the command prints the document");
    assert_eq!(printed, served);

    let file = std::env::temp_dir().join(format!("halogen-openapi-{}.json", std::process::id()));
    let path = file.to_str().expect("a UTF-8 path");
    app.command(&format!("halogen:openapi --panel admin --output {path}"))
        .await
        .assert_successful()
        .assert_error_output_contains("Wrote the OpenAPI document to");
    let written: Value = serde_json::from_str(&std::fs::read_to_string(&file).expect("the command writes the file"))
        .expect("the file holds the document");
    std::fs::remove_file(&file).ok();
    assert_eq!(written, served);

    app.command("halogen:openapi --panel shop")
        .await
        .assert_failed()
        .assert_error_output_contains("No panel `shop` serves an API");
}

/// The OpenAPI Initiative's JSON Schemas of OpenAPI 3.1, as `spec.openapis.org` publishes them.
fn openapi_registry() -> Registry<'static> {
    [
        (
            "schema-base/2025-09-15",
            include_str!("support/openapi/schema-base-2025-09-15.json"),
        ),
        (
            "schema/2025-09-15",
            include_str!("support/openapi/schema-2025-09-15.json"),
        ),
        (
            "dialect/2024-11-10",
            include_str!("support/openapi/dialect-2024-11-10.json"),
        ),
        ("meta/2024-11-10", include_str!("support/openapi/meta-2024-11-10.json")),
    ]
    .into_iter()
    .fold(Registry::new(), |registry, (name, json)| {
        let schema: Value = serde_json::from_str(json).expect("the schema is JSON");
        registry
            .add(format!("https://spec.openapis.org/oas/3.1/{name}"), schema)
            .expect("the schema registers")
    })
    .prepare()
    .expect("the schemas' references resolve")
}

#[laravel::test(app = beside_pages_app)]
async fn a_user_creates_a_token_for_the_api_of_a_panel_without_an_mcp_server(app: Application) {
    let created = app
        .post("/admin/access-tokens")
        .acting_as(&EDITOR)
        .with_password_confirmed(&EDITOR)
        .json(json!({ "name": "Nightly import", "scopes": ["read"], "resources": ["books"], "expiresInDays": 30 }))
        .await;
    created.assert_ok();
    let body = created.json();
    assert_eq!(
        body["token"]["grant"],
        json!({ "scopes": ["read"], "resources": ["Books"] })
    );
    assert!(body.get("mcpUrl").is_none(), "{body}");
}

#[laravel::test(app = beside_pages_app)]
async fn a_page_s_action_runs_through_the_api_with_its_input_s_pointers(app: Application) {
    let api = app.halogen::<User>().api(&EDITOR).scopes([Scope::Actions]);
    let ran = api.action::<Reindex>(json!({ "input": { "shelf": "rust" } })).await;
    ran.assert_ok();
    assert_eq!(ran.json(), json!({ "data": { "shelf": "rust", "books": 1 } }));
    api.action::<Reindex>(json!({ "input": {} }))
        .await
        .assert_problem(422, "/input/shelf");
}

#[laravel::test(app = beside_pages_app)]
async fn a_credential_without_the_actions_scope_is_refused_as_a_denial_of_the_api(app: Application) {
    let events = laravel::event::fake();
    let refused = app
        .halogen::<User>()
        .api(&EDITOR)
        .scopes([Scope::Read])
        .action::<Reindex>(json!({ "input": { "shelf": "rust" } }))
        .await;
    refused
        .assert_problem_status(403)
        .assert_header_contains("www-authenticate", "error=\"insufficient_scope\", scope=\"actions\"");
    assert_security_event::<AuthorizationDenied>(&events, |event| {
        matches!(&event.origin, Origin::Api { client, .. } if client == "API client")
            && event.path == "/admin/api/actions/reindex"
    });
}

// Every `$ref` of the document.
fn references(document: &Value) -> Vec<&str> {
    match document {
        Value::Object(members) => members
            .iter()
            .flat_map(|(key, value)| match value {
                Value::String(reference) if key == "$ref" => vec![reference.as_str()],
                _ => references(value),
            })
            .collect(),
        Value::Array(items) => items.iter().flat_map(references).collect(),
        _ => Vec::new(),
    }
}
