# Framework conventions, testing, and app bootstrap (laravel-rust 0.1.2 host skeleton + package test harness)

The host app is built in src/app.rs with `Application::configure()...` and has no `with_providers` call yet. src/main.rs calls `app::configure().run()`. With no subcommand, `run()` defaults to `serve`, which listens on SERVER_HOST:SERVER_PORT (default 127.0.0.1:8000). Tests use `#[laravel::test]`, which by default calls `::app::testing::create`. A package uses `#[laravel::test(app = path)]` instead.

Requests are built as `app.get/post/put/patch/delete(uri)`, chained with `.json/.form/.header/.acting_as(&user)`, then awaited into a TestResponse with `assert_*` methods and `.assert_inertia()`. Note that `acting_as` is a TestRequest method, not an Application method. `refresh_database()` gives each test its own numbered Postgres database copy and wraps the test in a rolled-back transaction.

The skeleton has no login page or routes and no auth middleware use. It does have a User model (`#[model]` + `#[derive(Authenticatable)]`, with a `PasswordHash` password), a UserFactory, the session guard `model::Users<User>`, and a default seeder that creates test@example.com with password "password". Guests hitting `Authenticate` routes therefore get 401, never a redirect.

The host's only Inertia page is GET / -> component "Welcome", with props laravelVersion plus the shared props name and status.

I ran 4 probes. Probes 1–3 ran in a scratch copy of the host; probe 4 was a scratch package crate. Results:
- (a) Provider routes added with `routing().web()` inherit the host's web group, including the host's HandleInertiaRequests, so the host's shared `name` prop leaks into admin pages.
- (b) `routing().routes()` (no group), combined with an explicit EncryptCookies, StartSession, PreventRequestForgery, `inertia::middleware(AdminInertia)` and Authenticate stack, isolates /admin: the host prop is absent, the admin share is present, a cross-site POST returns 419, guests get 401, and the host's Welcome page is unchanged. This is S1's core, verified.
- (c) `AssertablePage::component()` also checks that a page file exists in `<base_path>/resources/js/pages`, so in host tests "Halogen/..." components must be checked with `page().component`.
- (d) A package-style crate (laravel-rust default-features=false) with a test-only User model, a migrations fixture, `with_auth`, `with_providers`, `refresh_database` and `#[laravel::test(app = create_app)]` compiles and passes against local Postgres (about 33s cold build).

The docs TOC is not at laravel.com/rust/docs/0.x/documentation.md (that returns 404); it is on raw GitHub. The crate does not ship /docs, so the host's docs-path.sh points to a directory that does not exist.

## APIs
- **Application::configure** @ laravel-rust-0.1.2/src/foundation/mod.rs:119
```
pub fn configure() -> ApplicationBuilder
```

- **ApplicationBuilder::with_providers** @ laravel-rust-0.1.2/src/foundation/mod.rs:500
```
pub fn with_providers(mut self, configure: impl FnOnce(&mut Providers)) -> Self
```
Providers run after the framework's own providers, in the order added. App callbacks (with_routing etc.) run after every provider.
- **Providers::add** @ laravel-rust-0.1.2/src/foundation/provider.rs:192
```
pub fn add<P: ServiceProvider>(&mut self, provider: P) -> &mut Self
```

- **ServiceProvider** @ laravel-rust-0.1.2/src/foundation/provider.rs:66-113
```
pub trait ServiceProvider: Send + Sync + 'static { fn config(&self, config: &mut Config, env: &Env) {..} fn register(&self, app: &mut Registrar) {..} fn boot(&self, app: &Container) -> impl Future<Output = Result<()>> + Send {..} }
```
Import as laravel::foundation::ServiceProvider. Implementations may write `async fn boot`.
- **ApplicationBuilder::for_testing** @ laravel-rust-0.1.2/src/foundation/mod.rs:420
```
pub fn for_testing(self, base_path: impl AsRef<Path>) -> Self
```
Reads .env.testing or .env from base_path. Sets APP_ENV=testing, a fresh APP_KEY if unset, and fallbacks SESSION_DRIVER=memory, CACHE_STORE=memory, QUEUE_CONNECTION=sync, INERTIA_SSR=false, BCRYPT_ROUNDS=4.
- **ApplicationBuilder::with_env / with_envs** @ laravel-rust-0.1.2/src/foundation/mod.rs:460,481
```
pub fn with_env(self, key: impl Into<String>, value: impl Into<String>) -> Self; pub fn with_envs<K: Into<String>, V: Into<String>>(mut self, vars: impl IntoIterator<Item = (K, V)>) -> Self
```

- **ApplicationBuilder::refresh_database** @ laravel-rust-0.1.2/src/foundation/mod.rs:827
```
#[cfg(feature = "database")] pub fn refresh_database(self) -> Self
```
Gives each test its own numbered copy of the DATABASE_URL database, created automatically (the role needs CREATEDB; the local role has it). Each test runs in a transaction that is never committed. Copies are rebuilt when the crate recompiles. IDs are not reset between tests.
- **ApplicationBuilder::seed / seed_once** @ laravel-rust-0.1.2/src/foundation/mod.rs:854,897
```
pub fn seed<S, F>(self, seeder: S) -> Self where S: FnOnce() -> F + Send + 'static, F: Future<Output = Result<()>> + Send + 'static; pub fn seed_once<S, F>(self, seeder: S) -> Self where S: Fn() -> F, F: Future<Output = Result<()>>
```
seed_once panics unless the function is marked #[seeder].
- **ApplicationBuilder::with_migrations** @ laravel-rust-0.1.2/src/foundation/mod.rs:749
```
pub fn with_migrations(self, migrations: crate::db::Migrations) -> Self
```
Used with laravel::db::migrations!("dir"), with dir relative to the manifest. Verified in a package test.
- **ApplicationBuilder::with_auth** @ laravel-rust-0.1.2/src/foundation/mod.rs:567
```
pub fn with_auth(self, configure: impl FnOnce(&mut crate::auth::AuthConfig, &Config) + 'static) -> Self
```
Only the app registers guards; packages cannot (packages.md). Host: auth.session::<model::Users<User>>().
- **ApplicationBuilder::run / create / try_create** @ laravel-rust-0.1.2/src/foundation/mod.rs:934,954,984
```
pub fn run(self) -> ExitCode; pub fn create(self) -> Application; pub fn try_create(self) -> Result<Application, StartupError>
```
try_create fails when two routes share a method and URI.
- **Application::boot** @ laravel-rust-0.1.2/src/foundation/mod.rs:145
```
pub async fn boot(&self) -> Result<()>
```

- **Registrar::routing / middleware / views / migrations / commands / discover** @ laravel-rust-0.1.2/src/container/registrar.rs:329,335,341,437,386,675
```
pub const fn routing(&mut self) -> &mut Routing; pub const fn middleware(&mut self) -> &mut MiddlewareConfig; pub const fn views(&mut self) -> &mut ViewConfig; pub const fn migrations(&mut self) -> &mut crate::db::Migrations; pub const fn commands(&mut self) -> &mut Commands; pub fn discover(&mut self, crate_name: &str) -> &mut Self
```
discover(env!("CARGO_CRATE_NAME")) registers a package's #[singleton], #[command] and listeners. Only the `app` crate is discovered automatically.
- **Routing::web / api / routes / assets** @ laravel-rust-http-0.1.2/src/routing/files.rs:26,33,39,56
```
pub fn web(&mut self, routes: impl FnOnce(&mut Router) + 'static) -> &mut Self; pub fn api(..) -> &mut Self; pub fn routes(&mut self, routes: impl FnOnce(&mut Router) + 'static) -> &mut Self; pub fn assets(&mut self, namespace: &str, files: Embedded) -> &mut Self
```
`routes` registers routes with no middleware group; this is the key to S1 isolation (verified). `assets` serves files at /vendor/<ns>/<path>. The pub field `assets` at files.rs:21 is #[doc(hidden)], so do not use it.
- **Router::without_middleware** @ laravel-rust-http-0.1.2/src/routing/router.rs:349
```
pub fn without_middleware<M: 'static>(&mut self) -> RouteGroup<'_>
```
Needs the concrete type. Halogen cannot name the host's HandleInertiaRequests, so prefer Routing::routes.
- **Session/CSRF/cookie middleware** @ laravel-rust-http-0.1.2/src/cookie/mod.rs:37; src/session/middleware.rs:38; src/session/forgery.rs:45,55; re-exports laravel-rust-0.1.2/src/cookie.rs:30, src/session/mod.rs:39, src/http/middleware.rs
```
laravel::cookie::EncryptCookies (#[derive(Default)]); laravel::session::StartSession (unit, Default); laravel::http::middleware::PreventRequestForgery::new() -> Self
```
Verified usable as .middleware(..) on a group under Routing::routes.
- **laravel::auth::Authenticate** @ docs authentication.md#protecting-routes; verified in probe
```
middleware unit struct (used as `.middleware(Authenticate)`)
```
Without a #[laravel::auth::page(login)] it returns 401 to everyone. Without StartSession before it on a group-less route, it returns 500 with "can't authenticate the user: this route has no request guard and no session" (verified).
- **inertia::Middleware** @ laravel-rust-http-0.1.2/src/inertia/mod.rs:37,64,70,110,133
```
pub trait Middleware: Send + Sync + 'static { fn root_view(&self, page: &RootPage<'_>) -> Result<Html>; fn version(&self) -> Option<String>; fn share(&self, request: &Request) -> impl Future<Output = Result<Props>> + Send; fn error_page(&self) -> Option<&str>; .. }
```
Wrapped with inertia::middleware(M) into Adapter<M> (mod.rs:677). route:list shows M's type name.
- **#[laravel::test]** @ laravel-rust-macros-0.1.2/src/testing.rs:33-87 (default factory ::app::testing::create at :64)
```
#[laravel::test] | #[laravel::test(app = path::to::factory)] on fn() or fn(app: Application), sync or async, may return Result
```
Runs on a new current-thread runtime (laravel::testing::__run, #[doc(hidden)], testing.rs:73) inside app.scope().
- **MakesHttpRequests** @ laravel-rust-0.1.2/src/testing/request.rs:50-84
```
pub trait MakesHttpRequests { fn request(&self, method: Method, uri: impl AsRef<str>) -> TestRequest; fn get/post/put/patch/delete(&self, uri: impl AsRef<str>) -> TestRequest }
```
Sends Sec-Fetch-Site: same-origin from 127.0.0.1, so CSRF passes. Send header("sec-fetch-site","cross-site") to test CSRF (got 419).
- **TestRequest builders** @ laravel-rust-0.1.2/src/testing/request.rs:195,218,293,313,364,384,411,263,500
```
pub fn header(self, name: &str, value: impl AsRef<str>) -> Self; pub fn token(self, token: impl AsRef<str>) -> Self; pub fn json(self, body: impl Serialize) -> Self; pub fn form(self, body: impl Serialize) -> Self; pub fn with_session(self, values: impl Serialize) -> Self; pub fn acting_as<U: crate::auth::Authenticatable>(self, user: &U) -> Self; pub fn from(self, page: &str) -> Self; pub fn with_cookies_from(self, response: &TestResponse) -> Self; pub fn follow_redirects(self) -> Self
```
json() sets both Content-Type and Accept to application/json. acting_as does not store the user in the session.
- **TestResponse assertions** @ laravel-rust-0.1.2/src/testing/response.rs:306,320-358,455,857,870,971,941,1022,1455,757,117,293,283,1776
```
assert_status(&self, expected: impl IntoStatusCode) -> &Self; assert_ok/assert_created/assert_unauthorized/assert_forbidden/assert_not_found/assert_unprocessable(&self) -> &Self; assert_redirect_to(&self, impl AsRef<str>); assert_json(&self, impl Serialize); assert_exact_json; assert_json_path(&self, &str, impl Serialize); assert_json_count_at(&self, &str, usize); assert_json_missing_path(&self, &str); assert_invalid(&self, &[&str]); assert_see(&self, &str); header(&self, &str) -> Option<&str>; json(&self) -> Value; text(&self) -> String; assert_authenticated_as<U>(&self, &U)
```

- **TestResponse::assert_inertia** @ laravel-rust-0.1.2/src/testing/response.rs:1242
```
#[cfg(feature = "inertia")] pub fn assert_inertia(&self) -> crate::inertia::AssertablePage
```
Calls pages_in(<base_path>/resources/js/pages) when that directory exists (response.rs:1271-1275).
- **AssertablePage** @ inertia-laravel-rust-0.1.1/src/testing.rs:147,102,187,247,259,211,108,165
```
pub fn component(&self, expected: &str) -> &Self; pub fn page(&self) -> &Page; pub fn has(&self, path: &str) -> &Self; pub fn missing(&self, path: &str) -> &Self; pub fn equals(&self, path: &str, expected: impl Serialize) -> &Self; pub fn has_count(&self, path: &str, count: usize) -> &Self; pub fn prop(&self, path: &str) -> Option<&Value>; pub fn url(&self, expected: &str) -> &Self
```
component() panics with 'has no page file' if the file is not in the host's pages dir (verified). For Halogen components, check assert_eq!(page.page().component, "...") instead (Page.component is pub, src/page.rs:18).
- **InteractsWithDatabase** @ laravel-rust-0.1.2/src/testing/database.rs:99,107,117
```
fn assert_database_has(&self, table: &str, columns: impl Serialize) -> DatabaseAssertion; fn assert_database_count(&self, table: &str, count: u64) -> DatabaseAssertion; fn assert_model_exists<M: Model>(&self, model: &M) -> DatabaseAssertion
```
Awaitable. Verified.
- **hash::make / check** @ laravel-rust-core-0.1.2/src/hash/mod.rs:58,90
```
pub async fn make(password: impl AsRef<str>) -> crate::Result<PasswordHash>; pub async fn check(password: impl AsRef<str>, hash: impl AsRef<str>) -> bool
```
create!/update! hash plain strings assigned to PasswordHash automatically (hashing.md). PasswordHash.0 is #[doc(hidden)] pub (hash/mod.rs:191); do not touch it.
- **Factory::state / count / create** @ laravel-rust-database-0.1.2/src/model/factory.rs:91,183,196
```
pub fn state(self, state: impl Fn(M::Create, &mut Faker) -> M::Create + Send + Sync + 'static) -> Self; pub fn count(self, count: usize) -> Many<M>; pub fn create(self) -> M::Create
```
Usage verified: User::factory().create().await? and create!(User::factory() { email: ".." }).await?
- **Server config** @ laravel-rust-core-0.1.2/src/config/server.rs:15-23
```
pub struct Server { #[env(with = host_from_env, default = "127.0.0.1")] pub host: String, #[env(with = port_from_env, default = 8000)] pub port: u16, .. }
```
Env vars SERVER_HOST / SERVER_PORT. `serve --host --port` overrides (src/foundation/commands.rs:40-71).

## Facts
- [V] Host bootstrap: main() -> app::configure().run(). configure() chains with_migrations(migrations!("database/migrations")), with_schema(schema!("database/schema")), with_auth(session::<model::Users<User>>), with_routing(web/api/channels/health("/up")) and with_middleware(web.append(inertia::middleware(HandleInertiaRequests)).append(example_middleware)). There is no with_providers call. — ~/Workspaces/laravel-rust/src/main.rs:7-9, src/app.rs:8-28
- [V] `cargo run` with no subcommand serves on 127.0.0.1:8000 (APP_URL=http://localhost:8000). Commands run as `cargo run -- <cmd>` or `laravel <cmd>`; the laravel CLI is installed at ~/.laravel/bin/laravel. The full dev loop is `laravel dev` / `npm run dev` (server + queue + vite). — foundation/console.rs default_to_serve; config/server.rs:18-23; package.json scripts; development.md; `which laravel`
- [V] Host route table: GET / (welcome::show), GET /api/version, POST /broadcasting/auth, /_workflow/resume, and ANY /{fallback} (abort 404). Web routes run EncryptCookies > StartSession > PreventRequestForgery > HandleInertiaRequests > example_middleware. — `cargo run -- route:list -v` in ~/Workspaces/laravel-rust
- [V] The host Inertia page to regression-test for S1 is GET / -> component "Welcome" with props laravelVersion (handler) plus shared props name and status (status is optional/null). This assertion passes: app.get("/").await.assert_ok().assert_inertia().component("Welcome").has("laravelVersion").has("name"). — src/http/handlers/welcome.rs:4; src/http/middleware/handle_inertia_requests.rs:7-12; probe tests/spike_probe.rs passed
- [V] Existing host tests are tests/welcome.rs (GET / -> 200) and tests/api.rs (/api/version JSON). `cargo test` passes in about 7s with local Postgres. src/testing.rs = crate::configure().for_testing(CARGO_MANIFEST_DIR).with_envs([...]).refresh_database(). — cargo test --locked output: 2 passed; src/testing.rs:9-29
- [V] The skeleton has no login, register or logout pages or routes and no #[laravel::auth::page]. Authenticate therefore returns 401 to guests (no redirect). — src/routes/web.rs; authentication.md#redirecting-guests; probe: GET /admin as guest -> 401
- [V] Users table columns: id bigint, name varchar, email varchar unique, email_verified_at timestamp null, password varchar, remember_token varchar(100) null, created_at, updated_at. The same migration creates a sessions table. The User model has #[serde(skip)] on password: PasswordHash and remember_token: Option<RememberToken>. — database/migrations/0001_01_01_000000_create_users_table.rs; src/models/user.rs:6-19; psql \d users
- [V] Seeding a user: `cargo run -- db:seed` runs #[seeder(default, without_events)] database(), which creates name 'Test User', email test@example.com, password 'password' (factory default). In tests use User::factory().create().await? or create!(User::factory(){ email: ".." }).await?. The factory has an .unverified() state. — database/seeders/mod.rs; src/models/user.rs:21-37; `cargo run -- db:seed --help`
- [V] The local Postgres at 127.0.0.1:5432 has DB `laravel` already migrated (3 migrations ran) with 0 users. The role ngoquocdat has CREATEDB, which refresh_database copies need. — pg_isready; migrate:status; psql select rolcreatedb -> t
- [V] laravel-rust 0.1.2 has rust-version = 1.99 and edition 2024; the local toolchain is rustc 1.100.1. Features: default = [inertia, minijinja]; database, database-postgres, database-mysql, database-sqlite, redis, sqs, s3, ses, search, reverb, opentelemetry. lib name = `laravel`. Host uses features [database-postgres, redis, sqs] plus defaults. — ~/.cargo/registry/.../laravel-rust-0.1.2/Cargo.toml [package] and [features]; host Cargo.toml
- [V] Package crates should depend on laravel-rust with default-features = false and enable only what they use (`inertia` for laravel::inertia, `database` for migrations and models). Put `minijinja` and a concrete DB driver (e.g. database-postgres) in [dev-dependencies]. Halogen needs features ["database","inertia"]. A probe crate with exactly this setup compiled and passed. — packages.md#creating-a-package and #testing-packages; scratchpad/pkgprobe/Cargo.toml probe
- [V] Routes a provider adds with Registrar::routing().web(..) inherit the host web group, including the host's HandleInertiaRequests and example_middleware. The host's shared prop `name` appeared on the admin page. — probe in scratch host copy: route:list -v --path admin and page.has("name") passed
- [V] Routing::routes(..) (no group) plus .prefix("/admin").middleware(EncryptCookies::default()).middleware(StartSession).middleware(PreventRequestForgery::new()).middleware(inertia::middleware(AdminInertia)).middleware(Authenticate) gives an isolated stack. The admin page has the admin share and not the host `name`; JSON POST works; a cross-site POST returns 419; a guest gets 401; host / still renders Welcome without the admin share. — probe tests/spike_probe2.rs (1 passed) + route:list -v showing only those 5 middleware
- [V] Group-less routes using Authenticate without StartSession return 500: "can't authenticate the user: this route has no request guard and no session; add `Authenticate::via::<G>()` to the route, or move it to the `web` group". — pkgprobe first run; laravel-rust-http-0.1.2/src/auth/guard.rs:354
- [V] AssertablePage::component(name) also asserts that resources/js/pages/<name>.{js,jsx,svelte,ts,tsx,vue} exists under the test app's base_path. In host tests, `.component("Halogen/Dashboard")` panics with 'has no page file'. — inertia-laravel-rust-0.1.1/src/testing.rs:147-160; laravel-rust-0.1.2/src/testing/response.rs:1271-1275; probe should_panic test passed
- [V] Package tests: #[laravel::test(app = create_app)] works. A test-only #[model] User + #[factory] in tests/, with_migrations(laravel::db::migrations!("tests/fixtures/migrations")), with_auth(session::<model::Users<User>>) and with_env("DATABASE_URL","postgres://ngoquocdat@127.0.0.1/halogen_test") + refresh_database() all work. The base DB need not exist; the framework created halogen_test_unit_1. — scratchpad/pkgprobe: test admin_ping_requires_auth ok; pg_database lists halogen_test_unit_1
- [V] Packages cannot register auth guards (only the app's with_auth can). Halogen must use the host's guard and be generic over the host's Authenticatable user type. — packages.md 'What a provider can add' (last paragraph)
- [V] Package assets: Registrar::routing().assets("halogen", laravel::embed!("dist")) serves /vendor/halogen/<path>. Link with vendor_asset("halogen","app.js") in templates (adds ?id=<hash>). Views: app.views().namespace("halogen", laravel::embed!("resources/views")), rendered as "halogen::app"; the host can override at resources/views/vendor/halogen/. The crate needs include = [.., "dist/**"]. — packages.md#views, #assets, #building-assets-with-vite; files.rs:56; view/config.rs:60; jinja.rs:167
- [V] The docs TOC URL https://laravel.com/rust/docs/0.x/documentation.md returns 404 (HTML). Other pages such as testing.md and packages.md return 200 text/markdown. The TOC is at https://raw.githubusercontent.com/laravel/rust-framework/0.x/docs/documentation.md. — curl -w %{http_code}
- [V] Docs pages relevant to packages and admin panels: packages.md (most important), container.md, lifecycle.md, routing.md, middleware.md, csrf.md, session.md, cookies.md, requests.md, validation.md, responses.md, errors.md, inertia.md (root view, shared data, error pages, testing pages), views.md, templates.md, head.md, urls.md (vendor_asset), authentication.md, authorization.md (policies), hashing.md, models.md, queries.md, pagination.md, schema.md, migrations.md, seeding.md, factories.md, search.md, console.md, configuration.md, testing.md. — documentation.md TOC (GitHub raw)
- [V] The published laravel-rust crate excludes /docs, so the host's .agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh prints a directory that does not exist. — Cargo.toml exclude = ["/docs", ..]; `ls laravel-rust-0.1.2/docs` -> No such file
- [V] laravel-rust 0.1.3 is on crates.io. A fresh package workspace that does not pin `=0.1.2` will resolve 0.1.3, while the host Cargo.lock pins 0.1.2. — cargo output in pkgprobe: 'Adding laravel-rust-* v0.1.2 (available: v0.1.3)'
- [V] Host conventions (AGENTS.md / skills): lean CRUD handlers (index/show/create/store/edit/update/destroy); policies via #[policy] in the model file; Valid<T> as the last handler argument; #[laravel::input] structs declare #[validate(anyone|authenticated)]; allow-list user-chosen sort columns; read time via laravel::now(); tests are HTTP feature tests with fakes and must not hardcode IDs. — AGENTS.md; .agents/skills/writing-laravel-rust-apps/SKILL.md §3,§5; testing-laravel-rust-apps/SKILL.md
- [U] Test-env Inertia GET / renders without a Vite manifest or public/build. At runtime (cargo run), host pages need `npm run build` or `npm run dev` for the Welcome assets. Without either, the vite() helper's exact failure mode is unknown (UNVERIFIED). — host public/ has only favicon.ico; tests pass; vite helper reads public/hot or public/build/manifest.json (laravel-vite-rust-0.1.1/src/lib.rs:53-56)

## Risks
- (high) Halogen routes registered via routing().web() get the host's Inertia middleware nested with Halogen's: double Inertia handling, host shared props leaking, and the wrong root view. → Use Registrar::routing().routes() with an explicit stack: EncryptCookies::default(), StartSession, PreventRequestForgery::new(), inertia::middleware(HalogenInertia), Authenticate. Verified to isolate. Keep route:list -v output as evidence.
- (medium) The host middleware order and set may drift: a host could append things like PreventStaleDatabaseReads to `web`, and Halogen's hand-copied stack would miss them. The global middleware still applies. → Document that the admin stack copies the web group's 3 framework middleware. Revisit if a public 'web group minus X' API appears.
- (medium) There is no login page in the skeleton, so /admin returns 401 in browsers and manual S1/S2 browser verification is impossible without logging in. A package marking #[laravel::auth::page(login)] may conflict with a host that defines its own (UNVERIFIED). → For the spike, verify via tests with acting_as. For manual checks, add a dev-only login route in a scratch copy of the host. Investigate whether a package-defined auth::page(login) collides (open question).
- (medium) The host directory must not be modified, yet S1/S2 need the host to depend on halogen and call with_providers. → rsync the host to scratch (excluding node_modules, target and .git) and add a path dep there; verified this workflow. Builds share the host build-dir via .cargo/config.toml build-dir but stay isolated by path hash. Alternatively put a sandbox app inside the halogen repo.
- (low) Package tests need Postgres plus a test-only users migration and User model in tests/. Package code must be generic over the host user type, so the test User is a stand-in. → tests/fixtures/migrations with a copy of the skeleton users+sessions migration; tests/common/mod.rs with the User model, factory and configure()/create_app(). Verified working.
- (low) refresh_database leaves DB copies behind: halogen_test_unit_N, plus laravel_* copies from the host probes. → These are harmless and reused between runs. Drop them with psql if needed.
- (low) Version drift between 0.1.2 (host lock) and 0.1.3 (latest). → Pin laravel-rust = "=0.1.2" in the halogen workspace during the spike.
- (medium) S2 browser rendering cannot be proven by cargo tests alone. Tests only see HTML and JSON, not React mounting. → Evidence ladder: (1) a test asserts the /vendor/halogen/app.js 200 and content-type, and that the /admin HTML contains the vendor_asset script tag and the page JSON; (2) curl a running server; (3) a manual browser check, or headless Playwright if available (UNVERIFIED tooling).

## Corrections
- The docs TOC is not served at https://laravel.com/rust/docs/0.x/documentation.md (404). Use https://raw.githubusercontent.com/laravel/rust-framework/0.x/docs/documentation.md. Individual pages such as https://laravel.com/rust/docs/0.x/packages.md do work.
- The host's docs-path.sh skill script does not lead to real docs: the crate excludes /docs.
- The host testing skill's example `app.acting_as(&user).post(...)` is wrong for 0.1.2. acting_as exists only on TestRequest (request.rs:384), so write `app.post(uri).acting_as(&user)`.
- 'Its own session/CSRF/auth middleware' (S1) must use Routing::routes (group-less) and re-add EncryptCookies, StartSession and PreventRequestForgery by hand. Routing::web would also run the host's HandleInertiaRequests (verified). Halogen cannot add its own guard; it reuses the host's session guard.
- Host tests cannot use AssertablePage::component("Halogen/...") because it checks the host pages dir. Use page().component equality instead.
- laravel-rust 0.1.3 exists. Pin `=0.1.2` in Halogen, or `cargo update --precise 0.1.2`, to match the host lockfile and the sources being cited.

## Open
- Can a package mark its own handler #[laravel::auth::page(login)] for an admin login, and what happens if the host also marks one (duplicate or startup error)? UNVERIFIED.
- Does Authenticate on the group-less /admin stack redirect to a Halogen login page once one exists, or does it need Authenticate configured per guard? Halogen cannot add guards, so admin login must reuse the host's session guard (Auth<U>::attempt).
- With no Vite manifest or hot file, how does the host's root view `{{ vite(...) }}` behave at runtime for the Welcome page? Tests pass; at runtime the host may need `npm run build`, which writes a gitignored public/build in the host. Do this only in the sandbox copy.
- Is there a public API to reuse the framework's default web-group list, rather than hand-copying EncryptCookies, StartSession and PreventRequestForgery? None found in Routing (files.rs exposes web/api/routes/assets/health/api_prefix only).
- Should Halogen's test DB use .env.testing in crates/halogen, or a hardcoded DATABASE_URL? CI needs a Postgres service with CREATEDB. SQLite in-memory (database-sqlite dev feature) is an alternative but may diverge from the host's Postgres SQL.
- Headless browser tooling (Playwright) for an automated S2 'React actually mounted' check is UNVERIFIED and not installed in the host package.json.

## Sketch
// ===== crates/halogen/Cargo.toml (spike) =====
// [dependencies]
// laravel-rust = { version = "=0.1.2", default-features = false, features = ["database", "inertia"] }
// serde = { version = "1", features = ["derive"] }
// serde_json = "1"
// [dev-dependencies]
// laravel-rust = { version = "=0.1.2", default-features = false, features = ["database-postgres", "minijinja"] }
// build.rs: println!("cargo::rerun-if-changed=tests/fixtures/migrations"); (also dist/ if embedded)
// [package] include = ["src/**", "resources/views/**", "dist/**", "Cargo.toml", "README.md", "LICENSE.md"]

// ===== crates/halogen/src/provider.rs (S1 route stack; VERIFIED shape in probe) =====
use laravel::auth::Authenticate;
use laravel::container::Registrar;
use laravel::cookie::EncryptCookies;
use laravel::foundation::ServiceProvider;
use laravel::http::middleware::PreventRequestForgery;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::session::StartSession;

pub struct HalogenServiceProvider;

struct HalogenInertia; // root_view -> "halogen::app" is another area's job (inertia::Middleware::root_view, inertia/mod.rs:64)

impl inertia::Middleware for HalogenInertia {
    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        Ok(props! { halogen => true })
    }
}

impl ServiceProvider for HalogenServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.views().namespace("halogen", laravel::embed!("resources/views"));
        app.routing().assets("halogen", laravel::embed!("dist"));
        app.routing().routes(|route| {
            route
                .prefix("/admin")
                .middleware(EncryptCookies::default())
                .middleware(StartSession) // REQUIRED before Authenticate on group-less routes
                .middleware(PreventRequestForgery::new())
                .middleware(inertia::middleware(HalogenInertia))
                .middleware(Authenticate)
                .group(|route| {
                    route.get("/", dashboard);
                });
        });
    }
}

pub async fn dashboard() -> Page {
    inertia::render("Halogen/Dashboard", props! { panel => "admin" })
}

// ===== crates/halogen/tests/common/mod.rs (VERIFIED in scratch pkgprobe) =====
use laravel::auth::{Authenticatable, RememberToken};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::model::{self, Faker, IntoCreate, create, factory, model};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User { name: fake.name(), email: fake.unique().email(), email_verified_at: laravel::now(), password: "password" })
    }
}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", "postgres://ngoquocdat@127.0.0.1/halogen_test") // or read from .env.testing in crate dir
        .with_migrations(laravel::db::migrations!("tests/fixtures/migrations")) // copy of skeleton users+sessions migration
        .with_auth(|auth, _| { auth.session::<model::Users<User>>(); })
        .with_providers(|providers| { providers.add(halogen::HalogenServiceProvider); })
        .refresh_database()
}

pub fn create_app() -> Application { configure().create() }

// ===== crates/halogen/tests/s1_routes.rs =====
mod common;
use common::User;
use laravel::testing::prelude::*;

#[laravel::test(app = common::create_app)]
async fn admin_is_isolated_and_protected(app: Application) -> laravel::Result<()> {
    app.get("/admin").await.assert_unauthorized();                       // no login page => 401
    let user = User::factory().create().await?;
    let response = app.get("/admin").acting_as(&user).await;
    response.assert_ok();
    let page = response.assert_inertia();
    assert_eq!(page.page().component, "Halogen/Dashboard");               // NOT .component(): checks pages dir
    page.has("panel").has("halogen");
    app.post("/admin/x").header("sec-fetch-site", "cross-site").json(json!({})).acting_as(&user).await.assert_status(419);
    Ok(())
}

// S2 evidence test (assets + HTML shell); expected strings depend on the halogen::app template
#[laravel::test(app = common::create_app)]
async fn bundle_is_served_without_node(app: Application) -> laravel::Result<()> {
    app.get("/vendor/halogen/app.js").await.assert_ok().assert_header_contains("content-type", "javascript");
    let user = User::factory().create().await?;
    app.get("/admin").acting_as(&user).await.assert_ok()
        .assert_see_html("/vendor/halogen/app.js")                    // vendor_asset adds ?id=hash
        .assert_see_html(r#"type="application/json""#);                // Inertia v3 page script
    Ok(())
}

// S3 JSON CRUD test shape (DynResource endpoints are another area; routes illustrative)
#[laravel::test(app = common::create_app)]
async fn users_resource_crud(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    app.get("/admin/api/users?sort=-name&search=ann&page=1").acting_as(&admin).await
        .assert_ok().assert_json_path_where("meta.total", |n: u64| n >= 1);
    app.post("/admin/api/users").json(json!({ "name": "", "email": "bad" })).acting_as(&admin).await
        .assert_unprocessable().assert_invalid(&["name", "email"]);
    app.post("/admin/api/users").json(json!({ "name": "Ann", "email": "ann@example.com", "password": "secret123" }))
        .acting_as(&admin).await.assert_successful();
    app.assert_database_has("users", json!({ "email": "ann@example.com" })).await;
    Ok(())
}

// ===== Host regression test (put in SCRATCH COPY of host, never in ~/Workspaces/laravel-rust) =====
// tests/halogen_does_not_break_host.rs
use app::models::User;
use laravel::testing::prelude::*;
#[laravel::test]
async fn host_welcome_unchanged(app: Application) -> laravel::Result<()> {
    app.get("/").await.assert_ok().assert_inertia()
        .component("Welcome").has("laravelVersion").has("name").missing("halogen");
    app.get("/api/version").await.assert_ok().assert_json(json!({ "laravel": laravel::VERSION }));
    let user = User::factory().create().await?;
    let page = app.get("/admin").acting_as(&user).await;
    page.assert_ok();
    let page = page.assert_inertia();
    assert_eq!(page.page().component, "Halogen/Dashboard");
    page.missing("name");                                                  // host share must not leak
    Ok(())
}

// ===== RUN/VERIFY PLAYBOOK =====
// Setup (once):
//   SANDBOX=$TMPDIR/halogen-sandbox; rsync -a --exclude node_modules --exclude target --exclude .git ~/Workspaces/laravel-rust/ $SANDBOX/
//   cd $SANDBOX && cargo add --path ~/Workspaces/halogen/crates/halogen   (sandbox only)
//   edit $SANDBOX/src/app.rs: Application::configure().with_providers(|p| { p.add(halogen::HalogenServiceProvider); }) ...
//   halogen workspace: pin laravel-rust "=0.1.2".
// S1:
//   cd ~/Workspaces/halogen && cargo test -p halogen --test s1_routes      -> passes (401 guest, page component, 419 cross-site)
//   cd $SANDBOX && cargo test                                              -> welcome.rs, api.rs, halogen_does_not_break_host.rs pass
//   cd $SANDBOX && cargo run -- route:list -v --path admin                  -> /admin lists EncryptCookies, StartSession, PreventRequestForgery,
//                                                                             HalogenInertia, Authenticate (NOT HandleInertiaRequests/example_middleware)
//   cargo run -- route:list -v --path /  -> GET / still has HandleInertiaRequests
// S2:
//   cd crates/halogen && npm run build (vite, base '/vendor/halogen/', outDir dist, fixed names app.js/style.css); cargo package --list | grep dist/
//   cd $SANDBOX && cargo run -- migrate && cargo run -- db:seed && env PATH=/usr/bin:/bin:$HOME/.cargo/bin cargo run   (no node on PATH; port 8000)
//   curl -s -o /dev/null -w '%{http_code} %{content_type}\n' http://localhost:8000/vendor/halogen/app.js   -> 200 text/javascript...
//   curl -s -i http://localhost:8000/admin -> 401 (no login page). For HTML shell: test with acting_as (above), or a sandbox-only dev login route
//   Browser: log in via the sandbox dev login, open /admin and confirm React renders "Halogen/Dashboard"; no requests to :5173; public/hot absent.
// S3:
//   cargo test -p halogen --test s3_users -> list/sort/filter/search/paginate JSON, 422 with field errors, create/update/delete persisted
//   (assert_database_has/missing), 403/404 when the policy denies.
