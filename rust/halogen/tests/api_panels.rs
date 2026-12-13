//! The panel's HTTP API and a panel without UI (P59 T59.1, T59.5), on a resource whose records no
//! test reads and an in-memory table of personal access tokens: what the panel serves without pages, its challenge to a
//! script without a credential, its problems, its limits, the boot's refusals, and its OpenAPI
//! document, validated as OpenAPI 3.1.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use halogen::action::{ActionDefinition, PageAction, PageActions};
use halogen::ai::{AccessTokenRow, AccessTokenStore, Mcp, PersonalAccessToken, Scope, TokenCredential};
use halogen::api::{Api, ApiAccess};
use halogen::events::{AuthorizationDenied, Origin};
use halogen::form::{Form, Operation, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Action, ActionResult, Input, Page, Panel, PanelPage, Renderer, any_user, schema};
use jsonschema::{Draft, Registry};
use laravel::auth::{Access, Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::rate_limit::Limit;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[path = "support/renderer/mod.rs"]
mod renderer;

use renderer::Fixture;

#[derive(Clone, Serialize, Deserialize)]
pub struct User {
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

/// The session guard's provider, which finds no user.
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

const EDITOR: User = User { id: 1 };

/// The personal access tokens, as a host's table keeps them: the user's key, the token and its hash.
static TOKENS: Mutex<Vec<(i64, PersonalAccessToken, String)>> = Mutex::new(Vec::new());
static NEXT_TOKEN: AtomicU64 = AtomicU64::new(1);

struct AccessTokens;

impl AccessTokenStore<User> for AccessTokens {
    async fn create(user: &User, row: AccessTokenRow) -> laravel::Result<PersonalAccessToken> {
        let token = PersonalAccessToken {
            id: format!("{:026}", NEXT_TOKEN.fetch_add(1, Ordering::Relaxed)),
            name: row.name,
            grant: row.grant,
            last_used_at: None,
            expires_at: row.expires_at,
            revoked_at: None,
            created_at: laravel::now().timestamp(),
        };
        tokens().push((user.id, token.clone(), row.token_hash));
        Ok(token)
    }

    async fn tokens(user: &User) -> laravel::Result<Vec<PersonalAccessToken>> {
        Ok(tokens()
            .iter()
            .filter(|(owner, token, _)| *owner == user.id && token.revoked_at.is_none())
            .map(|(_, token, _)| token.clone())
            .collect())
    }

    async fn find(id: &str) -> laravel::Result<Option<TokenCredential<User>>> {
        Ok(tokens()
            .iter()
            .find(|(_, token, _)| token.id == id)
            .map(|(owner, token, hash)| TokenCredential {
                user: User { id: *owner },
                token: token.clone(),
                token_hash: hash.clone(),
            }))
    }

    async fn touch(_id: &str) -> laravel::Result<()> {
        Ok(())
    }

    async fn revoke(_user: &User, id: &str) -> laravel::Result<()> {
        for (_, token, _) in tokens().iter_mut().filter(|(_, token, _)| token.id == id) {
            token.revoked_at = Some(laravel::now().timestamp());
        }
        Ok(())
    }

    async fn prune(_before: Timestamp) -> laravel::Result<u64> {
        Ok(0)
    }

    async fn has_table() -> laravel::Result<bool> {
        Ok(true)
    }
}

fn tokens() -> std::sync::MutexGuard<'static, Vec<(i64, PersonalAccessToken, String)>> {
    TOKENS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A book of the catalog, which no test reads from a database.
#[model]
pub struct Book {
    pub id: i64,
    pub isbn: String,
    pub title: String,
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
impl BookResource {
    fn form(form: Form<Book>) -> Form<Book> {
        form.components((
            TextInput::new(Book::isbn).required(),
            TextInput::new(Book::title).required().max_length(200),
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
impl SearchResource {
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

/// The desk's page, whose header reindexes the catalog.
struct DeskPage;

impl PanelPage for DeskPage {
    type User = User;
    const SLUG: &'static str = "desk";
}

impl Page for DeskPage {
    type Data = ();

    fn title() -> halogen::i18n::Label {
        "Desk".into()
    }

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

fn app_with(panel: fn() -> Panel<User>) -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(Users);
        })
        .with_auth(|auth, _| {
            auth.session::<Users>();
        })
        .with_providers(move |providers| {
            providers.add(panel());
        })
        .create()
}

fn api_only_app() -> Application {
    app_with(api_only)
}

fn beside_pages_app() -> Application {
    app_with(beside_pages)
}

/// The boot's report of `panel`.
fn boot_report(panel: &Panel<User>) -> String {
    let panic = catch_unwind(AssertUnwindSafe(|| assert_panel_boots(panel))).expect_err("the panel boots");
    *panic.downcast::<String>().expect("the report")
}

#[test]
fn a_panel_without_ui_boots_with_its_api_alone() {
    assert_panel_boots(&api_only());
    assert_panel_boots(&beside_pages());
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
            .login::<halogen::auth::PanelLogin<User>>()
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
fn an_api_without_personal_access_tokens_fails_to_boot() {
    let panel = Panel::new(any_user::<User>).without_ui().api(Api::new());
    let report = boot_report(&panel);
    assert!(
        report.contains("its API takes personal access tokens, which the panel keeps none of"),
        "{report}"
    );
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
fn an_action_of_no_page_fails_to_boot() {
    let panel = api_only().api(Api::new().action::<Reindex>());
    let report = boot_report(&panel);
    assert!(
        report.contains("its API serves the action `reindex`, which no page of the panel runs"),
        "{report}"
    );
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
async fn a_script_without_a_credential_gets_a_challenge_never_the_login_page(app: Application) {
    for method in [laravel::http::Method::GET, laravel::http::Method::POST] {
        let response = app
            .request(method, "/admin/api/books")
            .header("accept", "text/html")
            .await;
        response.assert_problem_status(401).assert_header(
            "www-authenticate",
            "Bearer resource_metadata=\"http://localhost/.well-known/oauth-protected-resource/admin/api\", \
                 scope=\"read\"",
        );
        assert_eq!(
            response.json(),
            json!({
                "title": "Unauthorized",
                "status": 401,
                "detail": "Send a personal access token in an `Authorization: Bearer` header.",
            })
        );
    }
    app.get("/admin/api/books")
        .token("halogen_not-a-token")
        .await
        .assert_problem_status(401)
        .assert_header_contains("www-authenticate", "error=\"invalid_token\"");
}

#[laravel::test(app = beside_pages_app)]
async fn an_api_beside_the_pages_challenges_a_guest_rather_than_redirecting(app: Application) {
    app.get("/admin/api/x")
        .header("accept", "text/html")
        .await
        .assert_problem_status(401);
    app.get("/admin/books").await.assert_redirect_to("/admin/login");
}

#[laravel::test(app = api_only_app)]
async fn the_protected_resource_s_metadata_names_the_api_and_no_authorization_server(app: Application) {
    let metadata = app.get("/.well-known/oauth-protected-resource/admin/api").await;
    metadata.assert_ok();
    let metadata = metadata.json();
    assert_eq!(metadata["resource"], "http://localhost/admin/api");
    assert_eq!(metadata["authorization_servers"], json!([]));
    assert_eq!(metadata["bearer_methods_supported"], json!(["header"]));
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
async fn a_credential_over_its_limit_gets_a_429_problem(app: Application) {
    let api = app.halogen::<User>().api(&EDITOR);
    for _ in 0..3 {
        api.openapi().await.assert_ok();
    }
    let refused = api.openapi().await;
    refused.assert_problem_status(429).assert_header_present("retry-after");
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
    let written = &books["post"]["requestBody"]["content"]["application/json"]["schema"];
    let form = BookResource::form(Form::new()).json_schema(Operation::Create, &Default::default());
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
