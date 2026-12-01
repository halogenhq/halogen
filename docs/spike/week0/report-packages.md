# packages, ServiceProvider, Registrar, routing, middleware, auth wiring (S1 + package plumbing for S2/S3)

I checked everything below against laravel-rust 0.1.2 source. Paths are relative to ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/. The host is the skeleton app in ~/Workspaces/laravel-rust.

**Provider.** `ServiceProvider` (laravel-rust-0.1.2/src/foundation/provider.rs:66) has three optional methods: `config(&self, &mut Config, &Env)`, `register(&self, &mut Registrar)` and `boot(&self, &Container) -> impl Future<Output=Result<()>> + Send`. It has no associated types. The host installs it with `Application::configure().with_providers(|p| { p.add(P); })`. Providers run after the framework's own providers. The app's callbacks (`with_config`, `with_routing`, `with_middleware`, ...) run after every provider, so the app can override what the provider registers.

**Registrar** gives a package these builders: `routing()`, `middleware()`, `views()`, `commands()`, `migrations()`, `schedule()`, `errors()`, `head()`, `events()`, `sessions()`, plus `discover(crate)`, `instance`, `singleton` and `config()`. It has no auth accessor. Its `auth: AuthConfig` field is `pub(crate)` (registrar.rs:84), and only `ApplicationBuilder::with_auth` reaches it (foundation/mod.rs:567). That is the concrete meaning of "packages cannot register auth guards". A package cannot call `AuthConfig::session` or mark auth pages; marking pages also needs the host to call `auth.discover("halogen")`. A package can still use the host's session guard through `Auth<U>`, `Authenticated<U>`, `Request::user::<U>()` and `Request::authenticated()`, and it can attach `Authenticate` or `Authenticate::via::<G>()` to its own routes.

**Routing.** A package has three entry points: `Routing::web` (joins the web group), `Routing::api` (gets the `/api` prefix and the api group) and `Routing::routes` (no group: only the global middleware plus whatever the route group adds). `Router::prefix`, `middleware`, `domain`, `without_middleware::<M>()` and `group` build nested groups. Route params come in through the `Params<T>` extractor or `request.route(name)`. Routes have no names: they are identified by handler `TypeId` through `route!(handler, ..)` or `laravel::url::route`. Registering the same method and path twice, for example if the host already has `/admin`, is a startup error (routing/table.rs:566).

**Default web group.** It is defined in laravel-rust-http-0.1.2/src/defaults.rs:12-30: `EncryptCookies::default()`, then `StartSession`, then `PreventRequestForgery::default()`. All three are public: `laravel::cookie::EncryptCookies`, `laravel::session::StartSession` and `laravel::http::middleware::PreventRequestForgery`. A package can compose them into its own `MiddlewareGroup`. The host app appends `inertia::middleware(HandleInertiaRequests)` and `example_middleware` to the web group itself (laravel-rust/src/app.rs).

**Package middleware scope.** `app.middleware().web(...)` from a package changes the whole host web group, not just the package's routes. To scope middleware to Halogen, Halogen attaches it to its own route group with `route.prefix(path).middleware(group).group(..)`. Order on a request is: global middleware, then the web/api group, then outer route-group middleware, then inner route-group middleware, then per-route middleware. Within each step the order is insertion order.

**Recommendation for S1: use `routing().routes()`, not `routing().web()`.** Under `web()`, admin routes inherit the host's `Adapter<app::HandleInertiaRequests>`. A package can't exclude it, because `without_middleware` matches by TypeId of the host's own type (inertia/mod.rs:679-687). Nesting a second Inertia middleware also breaks every Inertia GET. The outer InertiaLayer runs `protocol::before` (inertia-laravel-rust-0.1.1/src/axum/layer.rs:103 → protocol.rs:16-30) and answers 409 whenever the client's version differs from the host's. Halogen's version differs, so the page would reload forever.

Instead, register under `routes()` with Halogen's own group:
- `EncryptCookies::default()`
- `StartSession`
- `PreventRequestForgery::new()`
- `inertia::middleware(HalogenInertia)`, whose `root_view` renders `page.view("halogen::app")`
- an auth middleware

This shares the host's session, because StartSession reads the global session config (cookie name and driver), and the guard registry is global. So a user logged in on the host is logged in on `/admin`. Apart from the `api` check in `Request::expects_json`, nothing else in the framework special-cases the web group (routing/request.rs:13-27).

**Auth gaps.** The host skeleton registers `auth.session::<model::Users<User>>()` but marks no login page. `Authenticate` in a browser would therefore return 401 instead of redirecting. Halogen should either ship its own small redirect-to-`/admin/login` middleware using `request.authenticated()`, or ask the host to `auth.discover("halogen")` so Halogen's `#[laravel::auth::page(login)]` counts. The second option conflicts if the host later marks its own login page. `Auth<U>` only works when `U` is the session guard's user type, so Halogen must be generic over `U: Authenticatable`.

**Assets (S2).**
- `Routing::assets(ns, Embedded)` serves files at `/vendor/<ns>/<path>`.
- Only GET and HEAD are served.
- MIME type comes from `mime_guess`.
- Every response has an ETag and answers 304 on `If-None-Match`.
- `Cache-Control` is `public, max-age=31536000, immutable` only when the query has `?id=<hash>`; otherwise it is `no-cache`.
- A file in the host's `public/vendor/<ns>/` overrides the embedded one.
- Assets are served after route matching misses, from the router fallback chain `ServeDir(public)` → `ServeAssets` → fallback routes. That means global middleware applies to them and web middleware does not.
- `laravel::url::vendor_asset(ns, path) -> String` (also a template function) adds the 16-hex `?id=` hash. Chunks that Vite imports internally have no `?id`, so the browser revalidates them with 304s.
- In debug builds, embedded files are read from the package directory on disk.

**Views.** `ViewConfig::namespace(ns, impl Into<ViewSource>)` with `laravel::embed!("resources/views")`. The host can override a view by placing a file at `resources/views/vendor/<ns>/<view>.html`.

**Config.** Derive `Section` with `#[env("VAR", default = ..)]` and load it with `config.discover(env!("CARGO_CRATE_NAME"), env)` inside `ServiceProvider::config`. The host overrides it with `config.section_mut::<T>()` in `with_config`.

**Commands.** Use `#[laravel::console::command("name")]` functions plus `app.discover(env!("CARGO_CRATE_NAME"))`, or `app.commands().add::<C: Command>()`.

**Migrations.** `app.migrations().add(laravel::db::migrations!("database/migrations"))` requires the `database` feature. Package and app migrations run together in filename order, and two migrations with the same name stop the app from starting.

**Crate setup.** The `laravel-rust` lib name is `laravel` (Cargo.toml:176). `embed!` expands to `::laravel::embed::Embedded::__new`, so do not rename the dependency. Use `default-features = false` and enable `inertia` (plus `database` if Halogen ships migrations).

## APIs
- **ServiceProvider** @ laravel-rust-0.1.2/src/foundation/provider.rs:66-113 (pub as laravel::foundation::ServiceProvider)
```
pub trait ServiceProvider: Send + Sync + 'static {
    fn config(&self, config: &mut Config, env: &Env) { .. }
    fn register(&self, app: &mut Registrar) { .. }
    fn boot(&self, app: &Container) -> impl Future<Output = Result<()>> + Send { .. }
}
```
No assoc types. Impl may write `async fn boot`. Order: framework providers, package providers (add order), app callbacks. Boot error names provider (type_name).
- **Providers::add** @ laravel-rust-0.1.2/src/foundation/provider.rs:192
```
pub fn add<P: ServiceProvider>(&mut self, provider: P) -> &mut Self
```
Host: Application::configure().with_providers(|providers| { providers.add(halogen::Halogen::<User>::new()); })
- **ApplicationBuilder::with_providers** @ laravel-rust-0.1.2/src/foundation/mod.rs:500
```
pub fn with_providers(mut self, configure: impl FnOnce(&mut Providers)) -> Self
```
Runs providers after framework providers regardless of position in chain.
- **ApplicationBuilder::with_auth** @ laravel-rust-0.1.2/src/foundation/mod.rs:567
```
pub fn with_auth(self, configure: impl FnOnce(&mut crate::auth::AuthConfig, &Config) + 'static) -> Self
```
Only way to reach Registrar.auth (pub(crate), registrar.rs:84). AuthConfig::session panics on a second guard (laravel-rust-http-0.1.2/src/auth/mod.rs:525). AuthConfig::discover(crate) (mod.rs:551) lets host adopt a package's #[auth::page] marks.
- **Registrar::config** @ laravel-rust-0.1.2/src/container/registrar.rs:147
```
pub fn config(&self) -> &Config
```
Final config (after app with_config).
- **Registrar::routing** @ laravel-rust-0.1.2/src/container/registrar.rs:329
```
pub const fn routing(&mut self) -> &mut Routing
```
Registers before app with_routing.
- **Registrar::middleware** @ laravel-rust-0.1.2/src/container/registrar.rs:335
```
pub const fn middleware(&mut self) -> &mut MiddlewareConfig
```
Affects global/web/api for the whole app; app's with_middleware runs later and can remove/replace. Package sees only defaults here, not host's final web group (MiddlewareConfig.web is pub(crate), pipeline.rs:690).
- **Registrar::views** @ laravel-rust-0.1.2/src/container/registrar.rs:341
```
pub const fn views(&mut self) -> &mut ViewConfig
```

- **Registrar::commands** @ laravel-rust-0.1.2/src/container/registrar.rs:386
```
pub const fn commands(&mut self) -> &mut Commands
```
Commands::add: `pub fn add<C: Command>(&mut self) -> &mut Self` (laravel-rust-console-0.1.2/src/console/mod.rs:344).
- **Registrar::migrations** @ laravel-rust-0.1.2/src/container/registrar.rs:437
```
#[cfg(feature = "database")] pub const fn migrations(&mut self) -> &mut crate::db::Migrations
```
Migrations::add(&mut self, migrations: Self) -> &mut Self (laravel-rust-database-0.1.2/src/db/migrations.rs:85). Duplicate names fail startup.
- **Registrar::discover** @ laravel-rust-0.1.2/src/container/registrar.rs:675
```
pub fn discover(&mut self, crate_name: &str) -> &mut Self
```
Registers #[singleton]/#[bind] services, listeners, #[command] fns, scheduled tasks of that crate. Pass env!("CARGO_CRATE_NAME").
- **Registrar::instance / singleton / instance_as** @ laravel-rust-0.1.2/src/container/registrar.rs:452, 580, 487
```
pub fn instance<T: Send + Sync + 'static>(&mut self, service: T) -> &mut Self;
pub fn singleton<T, F, Fut>(&mut self, factory: F) -> &mut Self where T: Send + Sync + 'static, F: Fn(Container) -> Fut + Send + Sync + 'static, Fut: Future<Output = Result<T>> + Send + 'static;
pub fn instance_as<T: ?Sized + Send + Sync + 'static>(&mut self, service: Arc<T>) -> &mut Self
```
Handlers inject with laravel::container::Inject<T> (Inject<dyn Trait> works for instance_as).
- **Routing::web / api / routes** @ laravel-rust-http-0.1.2/src/routing/files.rs:26,33,39 (laravel::routing::Routing)
```
pub fn web(&mut self, routes: impl FnOnce(&mut Router) + 'static) -> &mut Self;
pub fn api(&mut self, routes: impl FnOnce(&mut Router) + 'static) -> &mut Self;
pub fn routes(&mut self, routes: impl FnOnce(&mut Router) + 'static) -> &mut Self
```
routes() = Group None: only global middleware + route-group/route middleware (table.rs:632-640). Closure is 'static FnOnce: move owned config in.
- **Routing::assets** @ laravel-rust-http-0.1.2/src/routing/files.rs:56
```
#[track_caller] pub fn assets(&mut self, namespace: &str, files: Embedded) -> &mut Self
```
Panics if namespace not plain (no '/'). Re-registering replaces. Fields `assets`/`health` on Routing are #[doc(hidden)] pub — don't use. Serving: routing/assets.rs:73-124.
- **Router group builders** @ laravel-rust-http-0.1.2/src/routing/router.rs:309-375, 407-532
```
pub fn prefix(&mut self, prefix: &str) -> RouteGroup<'_>;
pub fn middleware(&mut self, middleware: impl IntoMiddleware) -> RouteGroup<'_>;
pub fn domain(&mut self, domain: &str) -> RouteGroup<'_>;
pub fn without_middleware<M: 'static>(&mut self) -> RouteGroup<'_>;
pub fn group(&mut self, routes: impl FnOnce(&mut Self));
// RouteGroup<'a>: prefix/domain/middleware/with_head/without_middleware/scope_bindings (by value, -> Self), pub fn group(self, routes: impl FnOnce(&mut Router))
```
RouteGroup is #[must_use]. without_middleware also filters the web/api group via Route.excluded TypeIds (router.rs:498-502, table.rs:639).
- **Router verbs + fallback** @ laravel-rust-http-0.1.2/src/routing/router.rs:97-171, 298
```
pub fn get<H, T>(&mut self, uri: &str, handler: H) -> &mut Route where H: Handler<T>, T: 'static; (post/put/patch/delete/options/any same)
pub fn on<H, T>(&mut self, methods: &[Method], uri: &str, handler: H) -> &mut Route;
pub fn fallback<H, T>(&mut self, handler: H) -> &mut Route
```
Handler<T>: Clone + Send + Sync + 'static (handler.rs:72) – closures capturing Arc work. A fallback only covers URIs under its group's prefix (docs routing.md#fallback-routes).
- **Route per-route modifiers** @ laravel-rust-http-0.1.2/src/routing/router.rs:593, 620, 613
```
pub fn middleware(&mut self, middleware: impl IntoMiddleware) -> &mut Self;
pub fn without_middleware<M: 'static>(&mut self) -> &mut Self;
pub fn with_head(&mut self, head: Head) -> &mut Self
```
No route names; link by handler: laravel::url::route<H,T>(handler: H, parameters: impl RouteParams) -> Result<String> (routing/url.rs:50) / route! macro in prelude.
- **Params** @ laravel-rust-http-0.1.2/src/routing/params.rs:42-48
```
pub struct Params<T>(pub T);  impl<T, S> FromRequestParts<S> for Params<T> where T: DeserializeOwned + Send, S: Send + Sync
```
Tuple in URI order, or a struct by name. Non-parse = 404. Also Request::route(&self, name:&str)->Option<&str> (routing/request.rs:66), route_as<T: DeserializeOwned>(&self, name:&str)->Result<T> (:89).
- **MiddlewareGroup** @ laravel-rust-http-0.1.2/src/http/middleware/pipeline.rs:330-399 (laravel::http::MiddlewareGroup)
```
pub fn new() -> Self;
#[must_use] pub fn with(mut self, middleware: impl IntoMiddleware) -> Self;
pub fn append(&mut self, middleware: impl IntoMiddleware) -> &mut Self;
pub fn prepend(&mut self, middleware: impl IntoMiddleware) -> &mut Self;
pub fn remove<M: 'static>(&mut self) -> &mut Self;
pub fn replace(&mut self, middleware: impl IntoMiddleware) -> &mut Self;
pub fn contains<M: 'static>(&self) -> bool
```
IntoMiddleware impl'd for any Middleware, MiddlewareGroup, Layer<L>, limits, tuples ≤6. apply_to_router is #[doc(hidden)].
- **MiddlewareConfig** @ laravel-rust-http-0.1.2/src/http/middleware/pipeline.rs:687-799
```
pub fn web(&mut self, configure: impl FnOnce(&mut MiddlewareGroup)) -> &mut Self;
pub fn api(&mut self, configure: impl FnOnce(&mut MiddlewareGroup)) -> &mut Self;
pub fn append/prepend(&mut self, middleware: impl IntoMiddleware) -> &mut Self; // global
pub fn replace(&mut self, middleware: impl IntoMiddleware) -> &mut Self; // global+web+api
pub fn remove<M: 'static>(&mut self) -> &mut Self
```
`global` and `proxies` fields are #[doc(hidden)] pub. replace/remove don't touch route-group middleware, so host can't reconfigure Halogen's private stack this way.
- **Middleware trait** @ laravel-rust-http-0.1.2/src/http/middleware/pipeline.rs:48-56, 109-115
```
pub trait Middleware: Send + Sync + 'static {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = Result<Response>> + Send;
}
// Next: pub async fn run(self, request: Request) -> Response
```
Or #[laravel::http::middleware] on an async fn (extractor args before `request`, params after `next`).
- **Default web group (definition)** @ laravel-rust-http-0.1.2/src/defaults.rs:12-30
```
web: MiddlewareGroup::new().with(EncryptCookies::default()).with(StartSession).with(PreventRequestForgery::default())
```
Global: SecurityHeaders, TrustHosts, HandleCors, SpoofMethods, TrimStrings, ConvertEmptyStringsToNull. api: empty.
- **EncryptCookies** @ laravel-rust-http-0.1.2/src/cookie/mod.rs:37,72; re-exported laravel::cookie::EncryptCookies (laravel-rust-0.1.2/src/cookie.rs:30)
```
#[derive(Debug, Clone, Default)] pub struct EncryptCookies { .. }  pub fn except<I, S>(names: I) -> Self where I: IntoIterator<Item = S>, S: Into<String>
```
Must precede StartSession (session cookie must be encrypted).
- **StartSession** @ laravel-rust-http-0.1.2/src/session/middleware.rs:38; laravel::session::StartSession (laravel-rust-0.1.2/src/session/mod.rs:38-39)
```
#[derive(Debug, Clone, Copy, Default)] pub struct StartSession;
```
Uses global session config/driver → same cookie & store as host.
- **PreventRequestForgery** @ laravel-rust-http-0.1.2/src/session/forgery.rs:45-87; laravel::http::middleware::PreventRequestForgery (laravel-rust-0.1.2/src/http/middleware.rs:26)
```
#[derive(Debug, Clone, Default)] pub struct PreventRequestForgery {..}
pub fn new() -> Self; pub fn except<I, S>(mut self, paths: I) -> Self; pub const fn origin_only(mut self) -> Self; pub const fn allow_same_site(mut self) -> Self
```
Needs StartSession before it (else 500). Sets XSRF-TOKEN cookie; accepts _token, X-CSRF-TOKEN, X-XSRF-TOKEN, or Sec-Fetch-Site: same-origin.
- **inertia::middleware / Adapter / inertia::Middleware** @ laravel-rust-http-0.1.2/src/inertia/mod.rs:37-135, 154, 677-687, 883-947
```
pub const fn middleware<M: Middleware>(middleware: M) -> Adapter<M>;
pub trait Middleware: Send + Sync + 'static {
    fn root_view(&self, page: &RootPage<'_>) -> Result<Html> { page.view("app").render() }
    fn version(&self) -> Option<String> { None }
    fn share(&self, request: &Request) -> impl Future<Output = Result<Props>> + Send { .. }
    fn configure(&self, config: Config) -> Config { config }
    fn error_page(&self) -> Option<&str> { None }
}
// RootPage: pub fn view(&self, name: &str) -> View; pub fn head(&self) -> Html; pub fn body(&self) -> Html
```
Adapter ids = [TypeId::of::<M>(), TypeId::of::<Adapter<M>>()] → excludable only by naming host's M. Default version = host Vite manifest hash (mod.rs:976-979); SSR uses host bootstrap/ssr/app.js when INERTIA_SSR (mod.rs:981-987). Page::without_ssr(self)->Self (mod.rs:263).
- **Auth<U> / Authenticated<U>** @ laravel-rust-http-0.1.2/src/auth/guard.rs:178, 244, 283-303, 377-510, 826
```
pub struct Auth<U: Authenticatable>(..);  impl<U: Authenticatable, S: Send + Sync> FromRequestParts<S> for Auth<U>
pub async fn user(&self) -> Result<Option<U>>; pub async fn check(&self) -> Result<bool>;
pub async fn can<Args: Send, M>(&self, ability: impl Ability<U, Args, M>, args: Args) -> Result<bool>;
pub async fn authorize<Args: Send, M>(&self, ability: impl Ability<U, Args, M>, args: Args) -> Result<()>;
pub fn attempt<'a>(&'a self, login: &'a str, password: &'a Password) -> PendingAttempt<'a, U> // IntoFuture
#[derive(Debug, Clone)] pub struct Authenticated<U>(pub U);
```
U must be the session guard's user type (Registry::definition downcast, auth/mod.rs:625) unless a RequestGuard for U ran. Auth::of is #[doc(hidden)].
- **Request auth helpers** @ laravel-rust-http-0.1.2/src/auth/request.rs:27, 46
```
pub async fn user<U: Authenticatable>(&self) -> Result<Option<U>>;
pub async fn authenticated(&self) -> Result<bool>;
```
authenticated() is type-free → usable in a non-generic Halogen middleware.
- **Authenticate / Authenticate::via / RequestGuard** @ laravel-rust-http-0.1.2/src/auth/middleware.rs:29-41, 127; auth/mod.rs:490-499
```
#[derive(Debug, Clone, Copy, Default)] pub struct Authenticate;
pub fn via<G: RequestGuard>() -> AuthenticateVia<G>;
pub trait RequestGuard: Send + Sync + 'static { type User: Authenticatable; fn user(&self, request: &Request) -> impl Future<Output = Result<Option<Self::User>>> + Send; }
```
Authenticate redirects to the #[auth::page(login)] handler if marked, else 401 (middleware.rs:59-77). Host skeleton marks no login page.
- **ViewConfig::namespace** @ laravel-rust-http-0.1.2/src/view/config.rs:60
```
pub fn namespace(&mut self, namespace: &str, source: impl Into<ViewSource>) -> &mut Self
```
Render as "halogen::app". Host override at resources/views/vendor/halogen/app.html (packages.md#views).
- **embed! / Embedded** @ laravel-rust-macros-0.1.2/src/embed.rs:8-36; laravel-rust-core-0.1.2/src/embed.rs:17-44; laravel-rust-0.1.2/src/lib.rs:156-159
```
laravel::embed!("dir") -> laravel::embed::Embedded  // expands to ::laravel::embed::Embedded::__new(dir, FILES)
pub fn get(&self, path: &str) -> Option<&'static [u8]>
```
Path relative to CARGO_MANIFEST_DIR; skips dotfiles; new files need rebuild; debug + dir exists → reads disk. Embedded::__new is #[doc(hidden)]. Requires dependency to resolve as `laravel` (lib name, Cargo.toml:176).
- **url::vendor_asset** @ laravel-rust-http-0.1.2/src/routing/url.rs:100; laravel::url::vendor_asset; MiniJinja fn vendor_asset(ns, path) (view/jinja.rs:167)
```
#[track_caller] #[must_use] pub fn vendor_asset(namespace: &str, path: &str) -> String
```
Panics outside a Context. Appends ?id=<sha256[..8] hex> when the asset is registered.
- **Config::discover / set / section / section_mut** @ laravel-rust-core-0.1.2/src/config/mod.rs:341, 373, 414, 458
```
pub fn discover(&mut self, crate_name: &str, env: &Env) -> &mut Self;
pub fn set<T: Send + Sync + 'static>(&mut self, section: T) -> &mut Self;
pub fn section<T: Send + Sync + 'static>(&self) -> &T;
pub fn section_mut<T: Clone + Send + Sync + 'static>(&mut self) -> &mut T
```
#[derive(Section)] attrs: env, section (laravel-rust-macros-0.1.2/src/lib.rs:51); #[env("VAR", default = ".." | separator = ".." | required | seconds | minutes | with = fn)].
- **#[command] / Command** @ laravel-rust-0.1.2/src/console.rs:67-71; docs packages.md#commands
```
laravel::console::command (attribute: #[command("name")] on async fn, or #[command] on impl with handle)
```
Picked up by Registrar::discover(crate). App command with same name overrides.
- **Redirect::to** @ laravel-rust-http-0.1.2/src/http/redirect.rs:35
```
pub fn to(uri: impl Into<String>) -> Self
```
IntoResponse::into_response(self) -> Response (http/into_response.rs:62).

## Facts
- [V] The `web` group defaults are EncryptCookies → StartSession → PreventRequestForgery; the global defaults are SecurityHeaders, TrustHosts, HandleCors, SpoofMethods, TrimStrings, ConvertEmptyStringsToNull. — laravel-rust-http-0.1.2/src/defaults.rs:12-30
- [V] The host app adds Inertia to the web group itself: `web.append(inertia::middleware(HandleInertiaRequests)).append(example_middleware)`; its session guard is `auth.session::<model::Users<User>>()`; it marks no auth pages. — ~/Workspaces/laravel-rust/src/app.rs; grep for auth::page/Authenticate in src/ returns nothing
- [V] A package cannot register a guard: Registrar.auth is pub(crate) and only ApplicationBuilder::with_auth exposes it. — laravel-rust-0.1.2/src/container/registrar.rs:84 (no auth() method among the pub fns); foundation/mod.rs:567-569
- [V] An app has exactly one session guard; a second `AuthConfig::session` call panics. — laravel-rust-http-0.1.2/src/auth/mod.rs:525-541
- [V] `without_middleware::<M>()` on a group or route removes M from the route's own middleware and also filters it out of the web/api group by TypeId. — routing/router.rs:498-502, 620-624; routing/table.rs:632-640 (group.without(&route.excluded))
- [V] The host's Inertia adapter can only be matched by the host's own type M or by Adapter<M>, so a package cannot exclude it generically. — laravel-rust-http-0.1.2/src/inertia/mod.rs:679-687
- [V] Nested Inertia middleware breaks Inertia GETs: the outer InertiaLayer returns 409 + X-Inertia-Location when the client version differs from its own config version. — inertia-laravel-rust-0.1.1/src/axum/layer.rs:103 calls protocol::before; protocol.rs:16-30
- [V] Routes registered via `Routing::routes` get no group middleware (only global + route/group-attached). — routing/files.rs:38-41 (group None); table.rs:633-637 (None => MiddlewareGroup::new())
- [V] Apart from the `api` check in expects_json, nothing in the framework special-cases the `web` group; session, CSRF and auth work wherever StartSession etc. run. — grep Group::Web|Group::Api across all laravel-rust*-0.1.2/src: only files.rs, table.rs:634-635, routing/request.rs:16
- [V] Provider order: framework providers → package providers in add order → app callbacks. App with_middleware/with_routing run after every provider's register. — foundation/provider.rs:20-29,166-198; test at provider.rs:303-366; foundation/mod.rs:607-640 docs
- [V] Registering the same method and path twice (e.g. host and Halogen both own /admin) is a startup error. — laravel-rust-http-0.1.2/src/routing/table.rs:563-571
- [V] Vendor assets: GET/HEAD only, MIME from mime_guess, ETag ("<16 hex>"), 304 on If-None-Match, Cache-Control `public, max-age=31536000, immutable` only when the query has id=<hash>, otherwise `no-cache`. — laravel-rust-http-0.1.2/src/routing/assets.rs:73-124; hash = hex(sha256[..8]) core/embed.rs:105
- [V] Vendor assets are served from the router fallback chain: ServeDir(public) first (host override), then ServeAssets, then fallback routes. Global middleware wraps them and web middleware does not. — routing/table.rs:683-697; pipeline.rs:433 apply_to_router
- [V] Inertia's default asset version is the host's Vite manifest hash, and when INERTIA_SSR is on, SSR goes to the host's bootstrap/ssr/app.js. — laravel-rust-http-0.1.2/src/inertia/mod.rs:967-991
- [V] `Authenticate` redirects to the handler marked #[auth::page(login)]; with no such mark (the host skeleton's case) a browser gets a 401. — auth/middleware.rs:31-41, 59-77; docs authentication.md#marking-pages
- [V] `Auth<U>` fails unless U is the session guard's user type, or a RequestGuard for U already ran on the route. — auth/mod.rs:613-635 (definition downcast); guard.rs doc 172-177
- [V] The `laravel-rust` crate's lib name is `laravel`, and embed! hard-codes the `::laravel::` path. — laravel-rust-0.1.2/Cargo.toml:175-177; laravel-rust-macros-0.1.2/src/embed.rs:31-34
- [V] Default features are [inertia, minijinja]; a package should use default-features = false and enable `inertia` (and `database` for migrations). — laravel-rust-0.1.2/Cargo.toml:114-134; docs packages.md#creating-a-package
- [V] Handler bound is Clone + Send + Sync + 'static, so closures capturing Arc state and generic fns like `index::<U>` are valid handlers. — laravel-rust-http-0.1.2/src/routing/handler.rs:72
- [V] `Password` implements Deserialize and `PendingAttempt` implements IntoFuture, so `auth.attempt(&email, &pw).await?` works with a serde body. — laravel-rust-core-0.1.2/src/hash/mod.rs:266-268; laravel-rust-http-0.1.2/src/auth/guard.rs:826
- [V] #[doc(hidden)] items seen and to avoid: Routing.health/assets fields, Routing::collect, MiddlewareConfig.global/proxies, MiddlewareGroup::apply_to_router, Auth::of, Embedded::__new, Registrar::__service, AuthConfig::__page/finish, TrustProxies. — files.rs:18-21,83; pipeline.rs:432,688-693; guard.rs:308; core/embed.rs:24; registrar.rs:706; auth/mod.rs:563-571; http/middleware/mod.rs:21

## Risks
- (blocker) If Halogen registers via `routing().web()`, admin pages inherit the host's HandleInertiaRequests. The two nested Inertia layers return 409 on every Inertia GET (version mismatch), the host's share() runs on admin requests, and the host's root view wins on first load. → Register with `routing().routes()` and Halogen's own MiddlewareGroup: EncryptCookies → StartSession → PreventRequestForgery → inertia::middleware(HalogenInertia) → auth.
- (medium) Halogen's private stack does not track host customisations of the web group, such as `middleware.replace(PreventRequestForgery::new().except([..]))`, `EncryptCookies::except([..])`, or extra web middleware like tenancy or locale. → Expose a builder hook, e.g. `Halogen::new().middleware(|g: &mut MiddlewareGroup| ..)`, so the host can append, replace or remove in Halogen's group. Document that /admin does not run host web middleware.
- (high) The host skeleton marks no login page, so `Authenticate` gives browsers a 401 on /admin. Shipping #[auth::page(login)] in Halogen requires the host to call `auth.discover("halogen")` and conflicts with a host login page later. → Use Halogen's own redirect middleware built on `request.authenticated()`, plus a Halogen /admin/login page that uses Auth<U>::attempt. Optionally use `laravel::auth::Authenticate` when the host has a login page.
- (medium) Halogen must know the session guard's user type U for Auth<U>, policy checks and login. A mismatch fails at runtime with no compile-time error. → Make the provider generic (`Halogen::<User>::new()`) and add a boot() check that resolving the guard for U works (verification method UNVERIFIED; a test request in the package test suite is the reliable check).
- (medium) If the host sets INERTIA_SSR=true, Halogen pages are sent to the host's SSR bundle (inertia/mod.rs:981-987). → Call `.without_ssr()` on every Halogen Page (inertia/mod.rs:263). Overriding Gateway in `configure` is UNVERIFIED.
- (low) The default Inertia version is the host's Vite manifest hash, so Halogen bundle updates won't force a client reload, and host rebuilds reload admin pages for no reason. → Override `version()` with a build-time hash of dist/ (computed in build.rs) or env!("CARGO_PKG_VERSION").
- (low) Vite chunks that are not referenced through vendor_asset(?id=) get `no-cache` and a 304 round trip per chunk. → Build a single entry with codeSplitting false (as in the packages.md example), or accept the ETag revalidation.
- (medium) A route collision with a host /admin route, or a second Halogen panel, is a startup error. → Make the path configurable via a #[derive(Section)] HalogenConfig with HALOGEN_PATH defaulting to "/admin".
- (low) The global ConvertEmptyStringsToNull and TrimStrings middleware rewrite JSON input before DynResource validation (S3). → Account for this in Rules/DynResource; it is global, so a route cannot opt out (middleware.md#excluding-middleware).
- (low) Package migrations share the host's filename namespace; a duplicate name stops startup. → Prefix migration files with a timestamp and `halogen_`.

## Corrections
- S1's "own session/CSRF/auth middleware" should mean reusing the framework's EncryptCookies, StartSession and PreventRequestForgery types in a Halogen-owned MiddlewareGroup, not new implementations. Because they read the global session config, /admin shares the host's session cookie and store, and therefore its login.
- A package cannot attach middleware "to only its own group" through `app.middleware().web(..)`: that edits the host's whole web group. Scoping needs `route.prefix(..).middleware(group).group(..)` on routes registered with `Routing::routes`.
- Halogen cannot sit in the host's `web` group and stay isolated. It would inherit the host's Inertia middleware, which can't be excluded generically (TypeId of the host's own type), and the nested version check returns 409 on every Inertia GET.
- "Packages cannot register auth guards" concretely means: Registrar has no auth() accessor (its `auth` field is pub(crate)), so `AuthConfig::session` and auth-page discovery are reachable only through the host's `with_auth`. Using the host guard through `Auth<U>`, `Authenticated<U>`, `request.authenticated()`, `Authenticate` and `Authenticate::via` is fully allowed.
- Routes have no names. They are identified and linked by handler (`route!` / `laravel::url::route`), so there is no named-route API to research.
- The host skeleton marks no #[auth::page(login)], so plain `Authenticate` on /admin returns 401 to browsers instead of redirecting.

## Open
- Should Halogen own its login page via its own redirect middleware (recommended), or ship #[laravel::auth::page(login)] and ask the host to call `auth.discover("halogen")`? The second conflicts with any later host login page.
- How should host-specific web middleware (tenancy, locale, custom CSRF excepts) reach /admin? Proposal: a `Halogen::new().middleware(|group| ..)` builder hook that edits Halogen's private MiddlewareGroup.
- Is there a public way to check at boot() that the session guard's user type is U? Registry and Definition are not re-exported by laravel::auth (only Auth::of, which is doc-hidden). UNVERIFIED; fall back to an integration test.
- Exact name of the TestResponse redirect assertion (assert_redirect_to?) is UNVERIFIED; check laravel-rust-0.1.2/src/testing/response.rs.
- Can inertia::Middleware::configure disable SSR globally? ::inertia::Config has `ssr(gateway)` but no unset (inertia-laravel-rust-0.1.1/src/config.rs:118). For now use Page::without_ssr() per page.
- Does the host want /admin to send the host's SecurityHeaders and CORS? They are global and apply automatically; flagging only for CSP nonce use in the Halogen root view (laravel::view::csp_nonce exists; not examined).

## Sketch
// ===== crates/halogen/Cargo.toml (additions) =====
// [package]
// include = ["src/**", "resources/views/**", "dist/**", "database/**", "build.rs", "Cargo.toml", "README.md", "LICENSE.md"]
// [dependencies]
// laravel-rust = { version = "0.1.2", default-features = false, features = ["inertia"] }   # + "database" if migrations
// serde = { version = "1", features = ["derive"] }
// [dev-dependencies]
// laravel-rust = { version = "0.1.2", default-features = false, features = ["inertia", "minijinja", "database-sqlite"] }
// tokio = { version = "1", features = ["macros"] }

// ===== crates/halogen/src/config.rs =====
use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct HalogenConfig {
    #[env("HALOGEN_PATH", default = "/admin")]
    pub path: String,
}

// ===== crates/halogen/src/provider.rs =====
use std::marker::PhantomData;

use laravel::auth::{Auth, Authenticatable};
use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::cookie::EncryptCookies;
use laravel::foundation::ServiceProvider;
use laravel::hash::Password;
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::{IntoResponse, Json, Middleware, MiddlewareGroup, Next, Redirect, Request, Response};
use laravel::inertia::{self, Page, Props, RootPage, props};
use laravel::session::StartSession;
use laravel::view::Html;

use crate::config::HalogenConfig;

/// Build-time hash of dist/ (emitted by build.rs via cargo::rustc-env).
const ASSET_VERSION: &str = env!("HALOGEN_ASSET_VERSION");

pub struct Halogen<U>(PhantomData<fn() -> U>);

impl<U: Authenticatable> Halogen<U> {
    pub fn new() -> Self { Self(PhantomData) }
}

impl<U: Authenticatable> ServiceProvider for Halogen<U> {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env); // loads HalogenConfig
    }

    fn register(&self, app: &mut Registrar) {
        let path = app.config().section::<HalogenConfig>().path.clone();

        app.views().namespace("halogen", laravel::embed!("resources/views"));
        app.routing().assets("halogen", laravel::embed!("dist")); // /vendor/halogen/*
        app.discover(env!("CARGO_CRATE_NAME")); // #[command]s, #[singleton]s
        // #[cfg(feature = "database")]
        // app.migrations().add(laravel::db::migrations!("database/migrations"));

        let login = format!("{}/login", path.trim_end_matches('/'));
        // Outside the host `web` group on purpose: no host HandleInertiaRequests.
        app.routing().routes(move |route| {
            route.prefix(&path).middleware(stack()).group(|route| {
                route.get("/login", login_page);
                route.post("/login", login_store::<U>);
                route.middleware(HalogenAuthenticate { login }).group(|route| {
                    route.get("/", dashboard);
                    // S3 JSON endpoints (handlers owned by the DynResource area):
                    // route.get("/api/{resource}", resources::index::<U>);
                    // route.post("/api/{resource}", resources::store::<U>);
                    // route.patch("/api/{resource}/{id}", resources::update::<U>);
                    // route.delete("/api/{resource}/{id}", resources::destroy::<U>);
                    route.fallback(async || laravel::abort(404)); // only /admin/**
                });
            });
        });
    }
}

/// Same session/CSRF as the host `web` group, but Halogen's own Inertia.
fn stack() -> MiddlewareGroup {
    MiddlewareGroup::new()
        .with(EncryptCookies::default())
        .with(StartSession)
        .with(PreventRequestForgery::new())
        .with(inertia::middleware(HalogenInertia))
}

pub struct HalogenInertia;

impl inertia::Middleware for HalogenInertia {
    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        page.view("halogen::app").render()
    }

    fn version(&self) -> Option<String> {
        Some(ASSET_VERSION.to_owned())
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let _ = request;
        Ok(props! {
            halogen => props! { path => laravel::config().section::<HalogenConfig>().path.clone() },
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("halogen/Error")
    }
}

/// Guard-agnostic: works with whatever session guard the host registered.
#[derive(Clone)]
struct HalogenAuthenticate {
    login: String,
}

impl Middleware for HalogenAuthenticate {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if request.authenticated().await? {
            return Ok(next.run(request).await);
        }
        if request.expects_json() {
            return Err(laravel::abort_with(401, "Unauthenticated."));
        }
        Ok(Redirect::to(laravel::url::to(&self.login)).into_response())
    }
}

async fn login_page() -> Page {
    inertia::render("halogen/Login", props! {}).without_ssr()
}

#[derive(serde::Deserialize)]
struct Login {
    email: String,
    password: Password,
}

// Validation belongs to the Rules area; plain Json here for the spike.
async fn login_store<U: Authenticatable>(auth: Auth<U>, Json(form): Json<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password).await?; // regenerates session, stores user
    let path = &laravel::config().section::<HalogenConfig>().path;
    Ok(Redirect::to(laravel::url::to(path)))
}

async fn dashboard() -> Page {
    inertia::render("halogen/Dashboard", props! {}).without_ssr()
}

// ===== crates/halogen/resources/views/app.html =====
// <!DOCTYPE html>
// <html lang="en"><head>
//   <meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
//   <link rel="stylesheet" href="{{ vendor_asset("halogen", "style.css") }}">
//   <script type="module" src="{{ vendor_asset("halogen", "app.js") }}"></script>
//   {{ inertia_head }}
// </head><body>{{ inertia }}</body></html>
// (Alternative with no MiniJinja dependency: root_view returns
//  Html::raw(format!("<!DOCTYPE html><html><head>{}<script type=module src=\"{}\"></script></head><body>{}</body></html>",
//      page.head(), laravel::url::vendor_asset("halogen", "app.js"), page.body())))

// ===== crates/halogen/build.rs =====
// fn main() {
//     println!("cargo::rerun-if-changed=dist");
//     println!("cargo::rerun-if-changed=database/migrations");
//     // hash every file in dist/ (sorted) -> hex; then:
//     // println!("cargo::rustc-env=HALOGEN_ASSET_VERSION={hash}");
// }

// ===== host: ~/Workspaces/laravel-rust/src/app.rs (illustrative; do not edit in spike) =====
// Application::configure()
//     .with_providers(|providers| { providers.add(halogen::Halogen::<crate::models::User>::new()); })
//     ... existing with_auth / with_routing / with_middleware unchanged ...

// ===== crates/halogen/tests/package.rs =====
// use laravel::foundation::ApplicationBuilder;
// use laravel::testing::prelude::*;
// fn configure() -> ApplicationBuilder {
//     Application::configure()
//         .for_testing(env!("CARGO_MANIFEST_DIR"))
//         .with_auth(|auth, _| { auth.session::<laravel::model::Users<TestUser>>(); })
//         .with_providers(|p| { p.add(halogen::Halogen::<TestUser>::new()); })
// }
// #[laravel::test(app = || configure().create())]
// async fn assets_and_guest_redirect(app: Application) {
//     app.get("/vendor/halogen/app.js").await.assert_ok();          // content-type text/javascript (mime_guess)
//     app.get("/admin").await.assert_redirect_to("/admin/login");   // UNVERIFIED assertion name
// }

// ===== vite.config.ts (package frontend; base must match asset namespace) =====
// export default defineConfig({ base: '/vendor/halogen/', publicDir: false,
//   build: { outDir: 'dist', cssCodeSplit: false,
//     rolldownOptions: { input: 'resources/js/app.tsx',
//       output: { entryFileNames: 'app.js', assetFileNames: '[name][extname]', codeSplitting: false } } } });
