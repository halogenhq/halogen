# Inertia integration (server side)

Halogen can run its own Inertia middleware with its own root view, and it does not affect the host's Inertia pages. In 0.1.2, Inertia settings belong to each middleware instance and are rebuilt on every request. Nothing about the root view, version or shared props is global, except two settings: SSR on/off (from INERTIA_SSR) and the name of the head prop.

How it works: `laravel::inertia::middleware(M)` wraps any `M: inertia::Middleware` in an `Adapter<M>`. On each request it builds `inertia::Config::new().root_view(AppRootView{M})`. The version comes from `M::version()`, or the host's Vite manifest hash when that returns `None`. If `INERTIA_SSR` is on, it also adds an SSR gateway (laravel-rust-http-0.1.2/src/inertia/mod.rs:967-991). The root view is chosen by `M::root_view(&RootPage)`, which by default is `page.view("app").render()` (mod.rs:64-66). `page.view("halogen::app")` works once the views namespace `halogen` is registered.

Recommended setup: register `/admin` with `Registrar::routing().routes(..)`, which puts routes in no middleware group (routing/files.rs:39; routing/table.rs:632-640 returns an empty group for `group: None`). The host's `web` group, including its HandleInertiaRequests, then never runs on `/admin`. Halogen attaches its own `MiddlewareGroup`: EncryptCookies, StartSession, PreventRequestForgery, auth, then `inertia::middleware(HalogenInertia)`.

Do not put `/admin` inside the host's `web` group with a second Inertia middleware nested inside. The inner one does render the page with its own root view. But the outer (host) one first checks the version against the host's Vite hash and returns 409 on every Inertia GET whose version differs, so every admin navigation becomes a full reload. It also runs the host's `share()`. On redirects, its commit deletes the `inertia.errors` that the inner one just saved. And handler errors can render the host's Error page with the host's root view.

There is no per-response root-view override in the API. The only hook is `Page::with_view_data`, which a middleware's `root_view` can read through `RootPage::view_data()`.

The `vite()` helper only reads the host's `public/` directory (`public/build/manifest.json` and `public/hot`; view/mod.rs:663-665). A prebuilt bundle must instead be served with `routing().assets("halogen", embed!("dist"))` and linked with `vendor_asset("halogen", "app.js")`. Halogen should set its own `version()` from its embedded files.

Validation failures (`Valid<T>` / `InvalidInput` → `Redirect::back().with_errors`) are stored in the session under `errors`. They reach Inertia's `errors` prop through Laravel's `inertia::Session::pull` merge (mod.rs:1003-1022). 302 becomes 303 after PUT/PATCH/DELETE (protocol.rs:99-103).

S2 needs no Node as long as the host keeps `INERTIA_SSR` off, or Halogen calls `.without_ssr()` on every render.

## APIs
- **inertia::Middleware (trait)** @ laravel-rust-http-0.1.2/src/inertia/mod.rs:37-136 (re-exported as laravel::inertia::Middleware, laravel-rust-0.1.2/src/inertia.rs:51-57)
```
pub trait Middleware: Send + Sync + 'static {
    fn root_view(&self, page: &RootPage<'_>) -> Result<Html> { page.view("app").render() }
    fn version(&self) -> Option<String> { None }
    fn share(&self, request: &Request) -> impl Future<Output = Result<Props>> + Send { .. }
    fn configure(&self, config: Config) -> Config { config }
    fn error_page(&self) -> Option<&str> { None }
}
```
Not object-safe (async share returns impl Future), so implement it on a concrete struct. The middleware instance can carry state such as panel config or version. share() runs before the handler on every request; if it errors, the request fails. If you build a new Config inside configure(), do not call Config::root_view there: it would replace AppRootView, and with it the head merging and error propagation (doc at mod.rs:118-120).
- **inertia::middleware** @ laravel-rust-http-0.1.2/src/inertia/mod.rs:154
```
pub const fn middleware<M: Middleware>(middleware: M) -> Adapter<M>
```
Adapter<M>: IntoMiddleware (mod.rs:679-687). The group registers it under the TypeIds of both M and Adapter<M>, so route.without_middleware::<M>() and ::<inertia::Adapter<M>>() both remove it (tests/inertia.rs:181-186).
- **Handle<M>::handle (per-request Inertia wiring)** @ laravel-rust-http-0.1.2/src/inertia/mod.rs:691-771
```
impl<M: Middleware> crate::http::Middleware for Handle<M> { async fn handle(&self, request: Request, next: Next) -> Result<crate::http::Response> }
```
Private type. Each request gets a new InertiaLayer::new(middleware.configure(config(..))). The session is read from the laravel Session extension. If the response is a 409 carrying x-inertia-version, it calls session.reflash().
- **config() (internal Config builder)** @ laravel-rust-http-0.1.2/src/inertia/mod.rs:967-991
```
fn config<T: Middleware>(middleware: &Arc<T>, failure: &Arc<Mutex<Option<Error>>>, request: &Request) -> Config
```
Private. Version: M::version(), else version_with(vite.manifest_hash()), where vite is the HOST's public dir. SSR: when settings.inertia.ssr is on, it adds HttpGateway(hot_file=public/hot, bundle=bootstrap/ssr/app.js) for EVERY Inertia middleware, Halogen's included.
- **inertia::Config** @ inertia-laravel-rust-0.1.1/src/config.rs:46-146
```
pub fn new() -> Self; pub fn version(self, impl Into<String>) -> Self; pub fn version_with(self, impl Fn() -> String + Send + Sync + 'static) -> Self; pub fn root_view(self, impl RootView) -> Self; pub fn root_id(self, impl Into<String>) -> Self; pub fn share(self, impl Fn(&Request) -> Props + Send + Sync + 'static) -> Self; pub fn resolve_url_using(..) -> Self; pub fn ssr(self, impl Gateway) -> Self; pub fn encrypt_history(self, bool) -> Self; pub fn expose_shared_prop_keys(self, bool) -> Self; pub fn preserve_big_integers(self, bool) -> Self; pub fn all_errors(self, bool) -> Self; pub fn current_version(&self) -> String
```
Re-exported as laravel::inertia::Config. Once an SSR gateway is set, no method removes it; `ssr()` only replaces it. inertia::ssr::Gateway / HttpGateway are NOT re-exported by `laravel`.
- **RootPage** @ laravel-rust-http-0.1.2/src/inertia/mod.rs:883-947
```
pub struct RootPage<'a>; pub const fn page(&self) -> &PageObject; pub fn head(&self) -> Html; pub fn body(&self) -> Html; pub const fn ssr(&self) -> bool; pub const fn view_data(&self) -> &serde_json::Map<String, serde_json::Value>; #[track_caller] pub fn view(&self, name: &str) -> View
```
view(name) passes the template `page` (the page object), `inertia` (body HTML: `<script data-page="app" type="application/json">…</script><div id="app"></div>`, from inertia response.rs:293-310), `inertia_head` (head HTML) and the per-response view_data.
- **Page (laravel wrapper, returned from handlers)** @ laravel-rust-http-0.1.2/src/inertia/mod.rs:173-266; IntoResponse at 274-287
```
pub struct Page; pub fn with_status(self, impl IntoStatusCode) -> Self; pub fn with(self, key: impl Into<String>, value: impl IntoProp) -> Self; pub fn with_view_data(self, key: impl Into<String>, value: impl Serialize) -> Self; pub fn flash(self, key: impl Into<String>, value: impl Serialize) -> Self; pub fn with_header<K,V>(self, K, V) -> Self; pub fn encrypt_history(self, bool) -> Self; pub fn clear_history(self) -> Self; pub fn preserve_big_integers(self, bool) -> Self; pub fn without_ssr(self) -> Self
```
Returning a Page from a route with no Inertia middleware gives a 500.
- **inertia::render / share / flash / clear_history / encrypt_history / preserve_fragment / location** @ laravel-rust-http-0.1.2/src/inertia/mod.rs:417, 441, 469, 500, 515, 541, 557
```
pub fn render(component: impl Into<String>, props: impl IntoProps) -> Page; pub fn share(key: impl Into<String>, value: impl IntoProp) -> Result<()>; pub fn flash(key: impl Into<String>, value: impl serde::Serialize) -> Result<()>; pub fn clear_history() -> Result<()>; pub fn encrypt_history(encrypt: bool) -> Result<()>; pub fn preserve_fragment() -> Result<()>; pub fn location(url: impl AsRef<str>) -> Result<HttpResponse>
```
These use the request-local `Current` slot that the innermost Inertia middleware fills (bind at mod.rs:659-664).
- **Inertia (extractor)** @ laravel-rust-http-0.1.2/src/inertia/mod.rs:295-374; FromRequestParts 376-384 (Rejection = MissingInertiaLayer); OptionalFromRequestParts 386-394
```
#[derive(Clone, Debug)] pub struct Inertia(::inertia::Inertia); pub fn config(&self) -> &Config; pub fn render(&self, component: impl Into<String>, props: impl IntoProps) -> Page; pub fn share(&self, ..) -> &Self; pub fn flash(&self, ..) -> &Self; pub fn with_errors(&self, errors: impl Into<ValidationErrors>) -> &Self; pub fn with_errors_in(&self, bag: impl Into<String>, errors: impl Into<ValidationErrors>) -> &Self; pub fn back(&self) -> HttpResponse; pub fn back_with_errors(&self, errors: impl Into<ValidationErrors>) -> HttpResponse; pub fn location(&self, url: impl AsRef<str>) -> HttpResponse
```
Request::inertia(&self) -> Option<Inertia> is at mod.rs:1034. HttpResponse = http::Response<String> (inertia lib.rs).
- **Router::inertia** @ laravel-rust-http-0.1.2/src/inertia/mod.rs:1054
```
pub fn inertia(&mut self, uri: &str, component: &str) -> &mut crate::routing::Route
```
Handler-less page that gets only the shared props.
- **Prop helpers** @ inertia-laravel-rust-0.1.1/src/props/mod.rs:274-477; props/prop.rs:137-323
```
pub fn lazy<F,Fut,T,M>(callback: F) -> Prop; pub fn try_lazy<F,Fut,T,E>(callback: F) -> Prop; pub fn optional<..>(callback: F) -> Prop; pub fn defer<..>(callback: F) -> Prop; pub fn once<..>(callback: F) -> Prop; pub fn null() -> Prop; pub fn always(value: impl IntoProp) -> Prop; pub fn merge(value: impl IntoProp) -> Prop; pub fn deep_merge(value: impl IntoProp) -> Prop; pub fn scroll<P>(page: P) -> Prop; Prop::{optional, deferred, group, rescue, always, merge, deep_merge, append, prepend, match_on, once, until, fresh_if, when, live, throttle}
```
F: FnOnce() -> Fut + Send + 'static, so closures must be `async move` and own their captures. Partial reloads use X-Inertia-Partial-Component/-Data/-Except (header.rs:17-24) and apply only when the partial component equals the rendered component (props/resolver.rs:46-49).
- **InertiaLayer::handle_with** @ inertia-laravel-rust-0.1.1/src/axum/layer.rs:82-128
```
pub async fn handle_with<F, Fut, H, HFut, E>(&self, request: http::Request<Body>, next: F, failed: H) -> Result<Response, E>
```
Not used directly. Order: protocol::before (version 409), insert Inertia extension (this overwrites any outer instance), run next, render the PendingRender, inertia.commit(status), protocol::after.
- **protocol::before / after** @ inertia-laravel-rust-0.1.1/src/protocol.rs:16-34, 46-73
```
pub fn before(request: &Request, config: &Config) -> Option<HttpResponse>; pub fn after(request: &Request, response: &mut response::Parts, body_is_empty: bool) -> Option<HttpResponse>
```
before: on an Inertia GET whose x-inertia-version != config version, returns 409 + X-Inertia-Location + X-Inertia-Version. after: adds Vary, turns an empty 200 into a redirect back, 302→303 after PUT/PATCH/DELETE/QUERY, and a redirect with #fragment → 409 X-Inertia-Redirect.
- **Routing::routes / Routing::assets** @ laravel-rust-http-0.1.2/src/routing/files.rs:39, 56
```
pub fn routes(&mut self, routes: impl FnOnce(&mut Router) + 'static) -> &mut Self; #[track_caller] pub fn assets(&mut self, namespace: &str, files: Embedded) -> &mut Self
```
routes() = no middleware group. assets() serves /vendor/<ns>/<path>; a file in public/vendor/<ns>/ overrides it; a ?id=<hash> query makes it cacheable as immutable (routing/assets.rs:81-90). From a provider, call these through Registrar::routing() (container/registrar.rs:329).
- **Registrar subsystem accessors** @ laravel-rust-0.1.2/src/container/registrar.rs:329, 335, 341, 359
```
pub const fn routing(&mut self) -> &mut Routing; pub const fn middleware(&mut self) -> &mut MiddlewareConfig; pub const fn views(&mut self) -> &mut ViewConfig; pub const fn head(&mut self) -> &mut HeadConfig
```
Provider registrations run before the app's own callbacks.
- **ViewConfig::namespace** @ laravel-rust-http-0.1.2/src/view/config.rs:60
```
pub fn namespace(&mut self, namespace: &str, source: impl Into<ViewSource>) -> &mut Self
```
`halogen::app` resolves to <source>/app.html. The host can override it with resources/views/vendor/halogen/app.html (view/finder.rs:278). Outside debug, the finder caches lookups.
- **RouteGroup / Router group builders** @ laravel-rust-http-0.1.2/src/routing/router.rs:309, 454, 498, 521
```
pub fn prefix(&mut self, prefix: &str) -> RouteGroup<'_>; impl RouteGroup { pub fn middleware(self, middleware: impl IntoMiddleware) -> Self; pub fn without_middleware<M: 'static>(self) -> Self; pub fn group(self, routes: impl FnOnce(&mut Router)) }
```
Group middleware (web/api) wraps route/group middleware, which wraps the handler (routing/table.rs:728-741).
- **MiddlewareGroup** @ laravel-rust-http-0.1.2/src/http/middleware/pipeline.rs:330-399; IntoMiddleware for MiddlewareGroup at 499, for M: Middleware at 505, for tuples at 638
```
pub fn new() -> Self; pub fn with(self, middleware: impl IntoMiddleware) -> Self; pub fn append(&mut self, impl IntoMiddleware) -> &mut Self; pub fn prepend(..); pub fn remove<M: 'static>(..); pub fn replace(..); pub fn contains<M: 'static>(&self) -> bool
```
MiddlewareGroup::apply_to_router is #[doc(hidden)] (pipeline.rs:424). MiddlewareConfig.web/.api are pub(crate), so a package cannot read the host's web group (pipeline.rs:687-695).
- **Session/CSRF middleware types** @ laravel-rust-http-0.1.2/src/cookie/mod.rs:36-39 (laravel::cookie::EncryptCookies); session/middleware.rs:37-38 (laravel::session::StartSession); session/forgery.rs:44-57 (laravel::http::middleware::PreventRequestForgery)
```
#[derive(Debug, Clone, Default)] pub struct EncryptCookies; #[derive(Debug, Clone, Copy, Default)] pub struct StartSession; impl PreventRequestForgery { pub fn new() -> Self }
```
Default web order: EncryptCookies, StartSession, PreventRequestForgery (pipeline.rs doc ~663; defaults.rs:23-24).
- **url::vendor_asset / view::csp_nonce / view::vite** @ laravel-rust-http-0.1.2/src/routing/url.rs:100; view/mod.rs:559, 588
```
pub fn vendor_asset(namespace: &str, path: &str) -> String; pub fn csp_nonce() -> Option<String>; pub fn vite<I, S>(entries: I) -> Html where I: IntoIterator<Item = S>, S: AsRef<str>
```
Template functions: vendor_asset (view/jinja.rs:167) and csp_nonce (jinja.rs:151; returns "" when unset). vite() always reads the host's public dir (view/mod.rs:663-665: Vite::with_public_dir(config.app.public_path(""))). It cannot target a package bundle.
- **Embedded / embed!** @ laravel-rust-core-0.1.2/src/embed.rs:17-44; macro laravel-rust-macros-0.1.2/src/embed.rs:11-56
```
pub struct Embedded (Clone, Copy); pub fn get(&self, path: &str) -> Option<&'static [u8]>; macro laravel::embed!("dir")
```
The macro expands to ::laravel::embed::Embedded::__new(..), which is #[doc(hidden)] (embed.rs:24), so the dependency must be named `laravel` (the lib name of laravel-rust). Files AND directories whose names start with '.' are skipped (embed.rs:40), so Vite's default dist/.vite/manifest.json is NOT embedded. EmbeddedInternals::files() is not exported.
- **Html** @ laravel-rust-http-0.1.2/src/http/html.rs:21, 33, 38
```
pub fn raw(markup: impl Into<String>) -> Self; pub fn into_string(self) -> String; impl Display
```
laravel::view::Html
- **HeadConfig::inertia_prop** @ laravel-rust-http-0.1.2/src/head/config.rs:71
```
pub fn inertia_prop(&mut self, name: impl Into<String>) -> &mut Self
```
Global. Default "head" (config.rs:28). The getter inertia_prop_name is on HeadConfigInternals, which is pub(crate) in laravel (laravel-rust-0.1.2/src/head.rs:50), so Halogen cannot read it.

## Facts
- [V] Inertia config (root view, version, shared props, SSR gateway) is built per middleware instance and per request, not held globally. — laravel-rust-http-0.1.2/src/inertia/mod.rs:696 `InertiaLayer::new(middleware.configure(config(middleware, &failure, &request)))`; config() at 967-991 uses only the middleware plus request.shared_config().
- [V] SSR on/off is global: INERTIA_SSR (config.inertia.ssr) adds the host's SSR gateway (public/hot, bootstrap/ssr/app.js) to every Inertia middleware, Halogen's included. — laravel-rust-core-0.1.2/src/config/inertia.rs:9-14; laravel-rust-http-0.1.2/src/inertia/mod.rs:981-987
- [V] If SSR fails or is unreachable, the page falls back to client rendering with a log (warn/debug for unreachable, error for SSR failure), so with SSR on, Halogen pages produce errors in the log but still render. — inertia-laravel-rust-0.1.1/src/ssr.rs:202-221; docs inertia.md 'Server-side rendering'
- [V] Page::without_ssr() skips the SSR gateway for that response. — laravel-rust-http-0.1.2/src/inertia/mod.rs:262-265; inertia response.rs:293-297 `match (&config.gateway, ssr)`
- [V] The root view used for a render comes from the Config of the ::inertia::Inertia instance that created the Response, not from whichever layer finishes rendering it. — inertia-laravel-rust-0.1.1/src/response.rs:206-207 (config = inertia.config()), 293-311 (document uses inertia.config().render_root_view)
- [V] With two Inertia middlewares nested on one route, the INNER one wins for the handler: it overwrites the Inertia request extension and the request-local Current slot, and its layer consumes the PendingRender first. — inertia axum/layer.rs:107-108 (parts.extensions.insert); laravel inertia/mod.rs:716-718 bind(); axum/response.rs:42-46 render() removes PendingRender, so the outer layer gets a plain response
- [V] In that nesting, the OUTER middleware still runs protocol::before with its own version. An Inertia GET whose X-Inertia-Version differs from the outer version gets 409 before the inner layer runs, so every navigation becomes a full reload. — inertia layer.rs:103-105; protocol.rs:16-34
- [V] In that nesting, the outer commit() runs after the inner one. On a redirect it forgets session key inertia.errors, which deletes errors the inner layer just saved through Inertia::with_errors / back_with_errors. — inertia inertia.rs:197-217; session/mod.rs:107-120 (expire forgets ERRORS when redirect); layer.rs:119
- [V] In that nesting, if the inner middleware has error_page()==None, a handler error renders through the outer's ErrorPages extension, i.e. the host's Error component and host root view. — laravel inertia/mod.rs:725-727 inserts ErrorPages only when error_page is Some; errors/mod.rs:466 reads request.extension::<ErrorPages>()
- [V] Routes registered with Routing::routes have group None and get no web/api group middleware; global middleware still applies. — routing/files.rs:38-42; routing/table.rs:632-640
- [V] route.without_middleware::<HostInertia>() can exclude the host's Inertia middleware, but only if the caller knows the host's concrete type. A package does not. — routing/router.rs:498-502; tests/inertia.rs:181-186
- [V] A package cannot read or clone the host's web group (fields are pub(crate)). — http/middleware/pipeline.rs:687-695
- [V] There is no API to pick a root view per response. The only per-response channel into root_view is Page::with_view_data, read through RootPage::view_data(). — inertia/mod.rs:204-207, 913-917; Middleware::root_view takes only &RootPage
- [V] The asset version defaults to a hash of the HOST's Vite manifest when Middleware::version returns None. — inertia/mod.rs:968-979; view/mod.rs:663-665
- [V] On a version-mismatch 409, Laravel reflashes the session so flash data survives the reload. — inertia/mod.rs:759-765
- [V] Validation errors from Valid<T>/InvalidInput on a browser request with a session become Redirect::back().with_errors(..), flashed under session key `errors` and keyed by form. Laravel's inertia::Session::pull merges them into Inertia's `errors` prop. — validation/invalid_input.rs:159-178; validation/responses.rs:20-30; inertia/mod.rs:1003-1022; the errors prop is added as always() in response.rs:213-216
- [V] Inertia requests (X-Inertia header) are not treated as expects_json unless they send Accept: application/json or the route is in the api group, so invalid input on an Inertia request redirects back. — routing/request.rs:13-28
- [V] The root view gets the page JSON as `<script data-page="{root_id}" type="application/json">..</script><div id="{root_id}"></div>` (root_id defaults to `app`). — inertia response.rs:299-306; config.rs:52
- [V] Laravel adds a lazy `head` prop (name from the global HeadConfig) to every page. A page or shared prop with that name gives a 500. — inertia/mod.rs:782-814; head/config.rs:28, 65-74
- [V] The packages docs recommend a prebuilt Vite bundle with deterministic names (app.js/style.css), base '/vendor/<ns>/', embedded with embed!("dist"), registered with app.routing().assets, and linked with vendor_asset. — docs packages.md 'Assets' and 'Building assets with Vite' (fetched https://laravel.com/rust/docs/0.x/packages.md)
- [V] The docs say Inertia works only on routes that run HandleInertiaRequests, and that outside debug mode the root view and Vite manifest are cached at startup. — docs inertia.md 'The Inertia middleware' and 'The root view'
- [V] The host skeleton registers inertia::middleware(HandleInertiaRequests) on web, with error_page Some("Error") and default version (Vite hash). Its client uses createInertiaApp({ serverHead: true }) with the @inertiajs/vite plugin and @inertiajs/react 3.8.0. — ~/Workspaces/laravel-rust/src/app.rs; src/http/middleware/handle_inertia_requests.rs; resources/js/app.tsx; node_modules/@inertiajs/react/package.json
- [V] In Inertia v3 createInertiaApp, resolve and setup are optional in the auto overload, and the `pages`, `serverHead` and `id` options exist. — ~/Workspaces/laravel-rust/node_modules/@inertiajs/react/types/createInertiaApp.d.ts:27-37; core/types/types.d.ts:473-488
- [V] PreventRequestForgery sets an XSRF-TOKEN cookie that Inertia sends back. — laravel-rust-http-0.1.2/src/session/forgery.rs:22

## Risks
- (blocker) Mounting /admin inside the host's web group puts the host Inertia middleware outside Halogen's. Result: a 409 full-reload loop on version mismatch, host share() running, Inertia::with_errors lost on redirects, and the host Error page or root view on handler errors. → Register admin routes with Registrar::routing().routes(..) (no group) and attach Halogen's own MiddlewareGroup [EncryptCookies, StartSession, PreventRequestForgery, auth, inertia::middleware(HalogenInertia)]. Add a spike test that the host's HandleInertiaRequests does not run on /admin (no `name` shared prop).
- (medium) Halogen's own session stack can drift from the host's web group: host-specific web middleware such as PreventStaleDatabaseReads, custom EncryptCookies::except, or a replaced PreventRequestForgery will not apply to /admin, because the package cannot read the host's web group. → Expose a HalogenPanel builder hook `middleware(|group: &mut MiddlewareGroup| ..)` so the host can add or replace middleware on the admin group. Document this.
- (medium) With INERTIA_SSR=true on the host, Halogen pages go to the host's SSR server, which does not know Halogen components. Each first visit logs an error and adds latency. → Have every Halogen render go through a helper that calls `.without_ssr()`. Alternatively, depend directly on inertia-laravel-rust =0.1.1 and set `config.ssr(inertia::ssr::HttpGateway::new().enabled(false))` in configure() (types not re-exported by laravel; UNVERIFIED that same-version type identity holds across the dep graph).
- (low) The head prop name is global (HeadConfig::inertia_prop) and Halogen cannot read it. If the host renames it, Halogen's client `serverHead: true` (prop `head`) stops matching and the head strings show up as an ordinary prop. → Document it. Optionally pass the name into the root view through a Halogen config section and use `serverHead: window.__halogenHeadProp`.
- (medium) embed! skips dot directories, so Vite's default dist/.vite/manifest.json is not embedded. Hashed chunk filenames then cannot be mapped. → Build with deterministic names (entryFileNames 'app.js', assetFileNames '[name][extname]', codeSplitting false) as packages.md does. Or set Vite build.manifest: 'manifest.json' to write dist/manifest.json, then read it with Embedded::get("manifest.json").
- (medium) version(): leaving it None makes the version the host's Vite hash. A Halogen bundle upgrade then never forces a reload, while a host rebuild forces admin reloads. → Return Some(hash of embedded app.js/style.css + CARGO_PKG_VERSION), computed once at register.
- (low) Root view through the `halogen::app` MiniJinja template needs the host's minijinja feature (on by default). A host built without it fails to render the root view with a 500. → Fall back to a raw Html root view (format! with page.head()/page.body() and vendor_asset URLs) behind a cfg or by default.
- (low) Relies on #[doc(hidden)] Embedded::__new indirectly through embed!, and requires the dependency to be named `laravel`. → Use `laravel = { package = "laravel-rust", version = "0.1.2", default-features = false, features = ["inertia"] }` or keep the crate name laravel-rust (lib name is already `laravel`).
- (low) Inertia <Link> between host pages and /admin returns a 409 and a full reload, because the versions differ. → This is the intended behaviour (different bundles). Use plain <a> links across the boundary.

## Corrections
- 'Inertia v3 + React' needs no Vite helper for the package. The framework's vite()/vite_react_refresh() helpers only read the host's public/build manifest and public/hot (view/mod.rs:663-665), so Halogen must emit its own tags with vendor_asset().
- embed!("dist") will NOT include Vite's default manifest at dist/.vite/manifest.json, because dot directories are skipped (laravel-rust-macros-0.1.2/src/embed.rs:40). Use deterministic file names, or set build.manifest to 'manifest.json'.
- 'Host needs no Node' holds only if the host keeps INERTIA_SSR off, or Halogen renders with .without_ssr(). The SSR setting is global and applies to every Inertia middleware.
- Halogen should not register /admin in the `web` group with a second Inertia middleware. It needs a groupless route registration (Routing::routes) with its own session/CSRF stack.

## Open
- Exact Providers API for registering a provider in tests (`with_providers(|p| p.add(..))`) was not checked in this area. UNVERIFIED.
- Whether `createInertiaApp` with no `setup` auto-mounts into #app at runtime: the types allow it (auto overload), but runtime behaviour without the @inertiajs/vite plugin is UNVERIFIED.
- Whether `const DIST: Embedded = laravel::embed!(..)` compiles in a const context (the macro builds a block with a `static`). The sketch uses a fn instead to avoid this.
- Auth middleware for the admin group (request.user / guard) belongs to the auth area. It must sit after StartSession and before the Inertia middleware if share() reads the user.
- Should the host be able to add or replace middleware on Halogen's group (e.g. its own PreventRequestForgery::except)? A panel builder hook is needed because the host's web group can't be read.
- Side note: while fetching docs I overwrote the shared files scratchpad/docs/{documentation,vite,frontend}.md with 404/HTML responses (vite.md and frontend.md return 404 at laravel.com/rust/docs/0.x; documentation.md returns HTML even with Accept: text/markdown). Other agents relying on those files should re-fetch.

## Sketch
// ===== halogen/Cargo.toml (relevant) =====
// [dependencies]
// laravel-rust = { version = "0.1.2", default-features = false, features = ["inertia"] }  # lib name is `laravel`
// serde_json = "1"
// [package] include = ["src/**", "resources/views/**", "dist/**", "Cargo.toml"]

// ===== halogen/src/lib.rs =====
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use laravel::container::Registrar;
use laravel::cookie::EncryptCookies;
use laravel::embed::Embedded;
use laravel::foundation::ServiceProvider;
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::{MiddlewareGroup, Request};
use laravel::inertia::{self, Inertia, Page, Props, RootPage, props};
use laravel::routing::Router;
use laravel::session::StartSession;
use laravel::view::Html;

fn dist() -> Embedded {
    laravel::embed!("dist") // Embedded: Copy. dist/.vite/** is NOT embedded (dot dirs are skipped)
}

/// Computed once at register. It changes whenever the prebuilt bundle changes.
fn asset_version() -> String {
    let dist = dist();
    let mut hasher = DefaultHasher::new();
    for file in ["app.js", "style.css"] {
        dist.get(file).hash(&mut hasher); // Embedded::get(&self, &str) -> Option<&'static [u8]>
    }
    format!("halogen-{}-{:016x}", env!("CARGO_PKG_VERSION"), hasher.finish())
}

#[derive(Clone)]
pub struct HalogenInertia {
    version: Arc<str>,
    path: Arc<str>,
}

impl inertia::Middleware for HalogenInertia {
    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        // Template gets: page, inertia (body), inertia_head, plus view_data
        page.view("halogen::app").render()
    }

    fn version(&self) -> Option<String> {
        Some(self.version.to_string())
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let _ = request; // auth user etc. comes from the auth area; keep it lean
        Ok(props! {
            halogen => serde_json::json!({ "path": &*self.path, "brand": laravel::config().app.name.clone() }),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Halogen/Error") // keeps errors inside the admin bundle
    }
}

pub struct HalogenServiceProvider {
    pub path: String, // "/admin"
}

impl ServiceProvider for HalogenServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.views().namespace("halogen", laravel::embed!("resources/views"));
        app.routing().assets("halogen", dist()); // served at /vendor/halogen/*

        let inertia_mw = HalogenInertia { version: asset_version().into(), path: self.path.as_str().into() };
        let prefix = self.path.clone();

        // No group: the host's `web` group (and its HandleInertiaRequests) never runs here
        app.routing().routes(move |route: &mut Router| {
            route
                .prefix(&prefix)
                .middleware(
                    MiddlewareGroup::new()
                        .with(EncryptCookies::default())
                        .with(StartSession)
                        .with(PreventRequestForgery::new())
                        // .with(HalogenAuthenticate)  <- auth area
                        .with(inertia::middleware(inertia_mw)),
                )
                .group(|route| {
                    route.get("/", dashboard);
                    route.get("/users", users_index);
                });
        });
    }
}

/// Every Halogen page goes through here. This keeps the host's SSR server out of it.
pub fn render(inertia: &Inertia, component: &str, props: Props) -> Page {
    inertia.render(component, props).without_ssr()
}

pub async fn dashboard(inertia: Inertia) -> Page {
    render(&inertia, "Halogen/Dashboard", props! { title => "Dashboard" })
}

pub async fn users_index(inertia: Inertia) -> Page {
    render(
        &inertia,
        "Halogen/Resources/Index",
        props! {
            resource => "users",
            // fetched after mount; supports router.reload({ only: ['records'] })
            records => inertia::defer(async move || serde_json::json!({ "data": [], "total": 0 })),
        },
    )
}

// Mutations (S3 JSON endpoints are plain JSON, not Inertia). For Inertia form posts:
// invalid input -> Redirect::back().with_errors(..) automatically (422 InvalidInput),
// so the `errors` prop fills in by itself. Flash: inertia::flash("toast", "Saved")?; Ok(Redirect::back())

// ===== halogen/resources/views/app.html  (view name "halogen::app") =====
// <!DOCTYPE html>
// <html lang="en">
//   <head>
//     <meta charset="utf-8">
//     <meta name="viewport" content="width=device-width, initial-scale=1">
//     <link rel="stylesheet" href="{{ vendor_asset("halogen", "style.css") }}">
//     <script type="module" src="{{ vendor_asset("halogen", "app.js") }}" nonce="{{ csp_nonce() }}"></script>
//     {{ inertia_head }}
//   </head>
//   <body>{{ inertia }}</body>
// </html>

// Raw fallback with no MiniJinja needed (inside impl inertia::Middleware):
// fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
//     Ok(Html::raw(format!(
//         "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><link rel=\"stylesheet\" href=\"{css}\"><script type=\"module\" src=\"{js}\"></script>{head}</head><body>{body}</body></html>",
//         css = laravel::url::vendor_asset("halogen", "style.css"),
//         js = laravel::url::vendor_asset("halogen", "app.js"),
//         head = page.head(), body = page.body(),
//     )))
// }

// ===== spike test (tests/inertia.rs in halogen) =====
// let app = Application::configure()
//     .with_providers(|p| { p.add(HalogenServiceProvider { path: "/admin".into() }); })  // UNVERIFIED: Providers::add name
//     .with_routing(|r, _| { r.web(|route| { route.inertia("/", "Welcome"); }); })
//     .with_middleware(|m, _| { m.web(|w| { w.append(inertia::middleware(HostInertia)); }); })
//     .create();
// app.get("/admin").await.assert_ok().assert_see_html("/vendor/halogen/app.js");   // first visit = halogen root view
// app.get("/admin").header("x-inertia", "true").header("x-inertia-version", V).await
//     .assert_ok().assert_inertia().component("Halogen/Dashboard");
// app.get("/admin").header("x-inertia", "true").header("x-inertia-version", "stale").await.assert_status(409);
// app.get("/").await.assert_ok();  // host root view untouched

/* ===== halogen/vite.config.ts ===== */
// import react from '@vitejs/plugin-react';
// import tailwindcss from '@tailwindcss/vite';
// import { defineConfig } from 'vite';
// export default defineConfig({
//   base: '/vendor/halogen/',
//   publicDir: false,
//   plugins: [react(), tailwindcss()],
//   build: {
//     outDir: 'dist', cssCodeSplit: false, manifest: 'manifest.json',
//     rolldownOptions: { input: 'resources/js/app.tsx',
//       output: { entryFileNames: 'app.js', assetFileNames: '[name][extname]', codeSplitting: false } },
//   },
// });

/* ===== halogen/resources/js/app.tsx ===== */
// import '../css/app.css';
// import { createInertiaApp } from '@inertiajs/react';
// import type { ComponentType } from 'react';
// const pages = import.meta.glob<{ default: ComponentType }>('./pages/**/*.tsx', { eager: true });
// void createInertiaApp({
//   resolve: (name) => pages[`./pages/${name.replace(/^Halogen\//, '')}.tsx`],
//   serverHead: true,            // must match the global HeadConfig::inertia_prop (default "head")
//   progress: { color: '#4f46e5' },
// });
