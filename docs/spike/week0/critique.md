# Halogen Week-0 cross-check

Path abbreviations: `H` = laravel-rust-http-0.1.2/src, `L` = laravel-rust-0.1.2/src, `D` = laravel-rust-database-0.1.2/src, `I` = inertia-laravel-rust-0.1.1/src.

I didn't only grep. I wrote a probe crate that builds S1, S2 and S3 together and ran it against local Postgres: `/private/tmp/claude-501/-Users-ngoquocdat-Workspaces-halogen/7e4e0cc4-10d7-4416-b78a-f11d73d263da/scratchpad/xcheck` (`src/lib.rs`, `tests/spike.rs`). `cargo test --test spike` → **2 passed**. The test app also had a host web group with its own Inertia middleware (version `host-v1`), a host web `fallback` (404), and `SESSION_DRIVER=database`. One gap: test requests send `Sec-Fetch-Site: same-origin`, so the XSRF-token path was never exercised.

## 1. Contradictions, resolved

| # | Conflict | Resolution |
|---|---|---|
| C1 | Reports 1 and 6, and packages.md, say a package should use `features = ["database", "inertia"]`. | **Wrong as written.** `database` with no driver feature does not compile: laravel-rust-database fails with 57 errors (E0004 on `AnyConnection`, `D/db/neutral.rs:132`, where every variant is behind `#[cfg(feature="database-*")]`). It only works when another crate turns on a driver: dev-deps under `cargo test`, or the host. `cargo build -p halogen`, `cargo publish` verify and docs.rs all fail. The probe needed `database-postgres` to build. |
| C2 | Report 1's sketch: `#[derive(serde::Deserialize)] struct Login` read with `Json<Login>`. | **Doesn't compile.** `Json<T>` requires `T: FromInput = DeserializeOwned + decoded::Project` (`H/validation/mod.rs:560-562`). Use `#[laravel::input] #[validate(anyone)]` on the struct (verified, login works). `Json<serde_json::Map<String,Value>>` also works (verified). |
| C3 | Report 4's `coerce()` uses `V::from(x)` for `laravel::db::Value`. | **Doesn't compile:** E0275, "overflow evaluating `Vec<_>: __Serialize`", on every `Value::from(..)` call. This happens even though `From<i64>` exists (`D/db/neutral/value.rs:258`) and also with `Value::from(id)` in a handler. Fix: `let v: laravel::db::Value<'static> = x.into();` or pass `x` straight to `eq`/`set`. Verified. |
| C4 | Report 3 says keep `error_page()` as `None`. Reports 1 and 2 return `Some("halogen/Error")`. | Both are right about different things. Error pages call `inertia.render(component, props)` without `without_ssr` (`H/inertia/mod.rs:958-963`), so with `INERTIA_SSR=true` they go to the host's SSR server. With `None`, errors render the framework's HTML error view (`H/errors/mod.rs:466-474`). The nesting problem report 2 described does not happen under `routes()`. **Use `Some(..)` when SSR is off.** |
| C5 | Where the docs TOC lives: reports 2 and 3 say "returns HTML", report 6 says 404. | Re-curled: `https://laravel.com/rust/docs/0.x/documentation.md` returns **404 text/html**. `raw.githubusercontent.com/laravel/rust-framework/0.x/docs/documentation.md` returns 200. Report 6 is right. |
| C6 | Report 2 isn't sure `embed!` works in a `const`. Report 3 says it does. | It does: `pub const ASSETS: Embedded = laravel::embed!("dist");` compiled. The expansion is a block with `static FILES` (`laravel-rust-macros-0.1.2/src/embed.rs:30-31`). |
| C7 | Where the auth middleware goes: report 2 puts it before Inertia, report 1 after. | Inertia reads the `Session` extension (`H/inertia/mod.rs:697`) and calls `share()` before the handler and before its version check (`:698`). StartSession must come before Inertia. Auth can sit inside Inertia, using report 1's nested group, so `/login` stays outside auth. Verified: a guest gets 302 to `/admin/login`, and a JSON guest gets 401. |
| C8 | Report 5 gives line numbers for `Rules::nullable` and `label`. | They are swapped. `label` is at `H/validation/mod.rs:1135` and `nullable` at `:1186`. |
| C9 | Report 1 marks `assert_redirect_to` UNVERIFIED. Report 2 marks `Providers::add` UNVERIFIED. | Both confirmed: `L/testing/response.rs:455` and `L/foundation/provider.rs:192`. |
| C10 | Report 3 says a host `fallback` doesn't hide `/vendor`. | Confirmed with the host fallback present: `/vendor/halogen/app.js` returns 200 javascript, and `/admin/nope` returns 404. |

## 2. Load-bearing claims re-verified

All statuses below come from the probe (compiled, or compiled and run) or from source.

| Claim | Status |
|---|---|
| `trait ServiceProvider { fn config(&self,&mut Config,&Env); fn register(&self,&mut Registrar); fn boot(&self,&Container)->impl Future<Output=Result<()>>+Send }` (`L/foundation/provider.rs:66-113`) | confirmed (impl compiled) |
| `pub fn add<P: ServiceProvider>(&mut self, provider: P) -> &mut Self` (`provider.rs:192`); `with_providers(mut self, impl FnOnce(&mut Providers))` (`L/foundation/mod.rs:500`) | confirmed (ran) |
| Registrar has no auth accessor: `pub(crate) auth` (`L/container/registrar.rs:84`), reachable only through `with_auth` (`mod.rs:567`) | confirmed |
| `Routing::routes(&mut self, impl FnOnce(&mut Router)+'static)` (`H/routing/files.rs:39`) puts routes in no group (`H/routing/table.rs:632-637`) | confirmed (ran: no host `host` prop, no host root view) |
| `MiddlewareGroup::new()/with(self, impl IntoMiddleware)` (`H/http/middleware/pipeline.rs:337,343`); `RouteGroup::middleware(self,..)->Self`, `group(self, FnOnce(&mut Router))` (`H/routing/router.rs:454,521`) | confirmed |
| `http::Middleware::handle(&self, Request, Next) -> impl Future<Output=Result<Response>>+Send` (`pipeline.rs:55`); `Next::run(self, Request) -> Response` (`:114`) | confirmed (`async fn` impl compiled) |
| `inertia::Middleware { root_view, version, share, configure, error_page }` (`H/inertia/mod.rs:37-136`); `middleware<M>(M)->Adapter<M>` with TypeIds `[M, Adapter<M>]` (`:677-687`) | confirmed |
| Default version = host Vite hash; SSR on/off is global (`H/inertia/mod.rs:967-991`) | confirmed (source) |
| `RootPage::view(&self,&str)->View` with `inertia`/`inertia_head` (`H/inertia/mod.rs:936-946`) plus `ViewConfig::namespace` (`H/view/config.rs:60`) → `halogen::app` | confirmed (ran: "HALOGEN ROOT", page JSON `version:"halogen-v1"`) |
| Version mismatch → 409 (`I/protocol.rs:16-34`) | confirmed (ran: `/admin` with `host-v1` → 409) |
| `embed!` → `::laravel::embed::Embedded::__new` (doc-hidden); `Routing::assets(ns, Embedded)` (`files.rs:56`); `url::vendor_asset(&str,&str)->String` (`H/routing/url.rs:100`) | confirmed (ran: `/vendor/halogen/app.js?id=d8a6bf4ae74c0b91`, content-type contains javascript) |
| `Builder::filter(impl IntoCondition)`, `db::any`, `col().contains`, `col().order(Direction)`, `"desc".parse::<Direction>()` | confirmed (ran: search, sort and page are correct) |
| `paginate(u64)->Paginate<Paginator<M>>`, `.page(impl Into<Option<u64>>)`, `.await`, `.with_path`, `.map`, Laravel JSON shape | confirmed (ran: `{current_page, data, links, total, ...}`, password absent) |
| `db::Value` conversions as written in report 4 (`V::from`) | **wrong** (C3): use `.into()` |
| `Values::new()`; `set(mut self, impl AsRef<str>, impl IntoExpr)` (`D/db/builder/expr.rs:2038-2051`); `Builder<M>::update_values(&self, Values)` (`D/model/update.rs:582`) | confirmed (source only, not run) |
| `Rules::validate(&self,&Map<String,Value>) -> Result<(),ValidationError>` (`H/validation/mod.rs:1362`), future is `Send` | confirmed (`assert_send` compiled; ran: 422 `{message, errors:{name,email,password}}`) |
| `DatabaseRules::unique_in::<String>(t,c).ignore(Option<i64>)` inside a `Rules::field` tuple | confirmed (ran: duplicate → 422; updating with own email → 200) |
| `#[laravel::input(fills=User)]` with `User::create().fill(f)` / `rec.update().fill(f)` | confirmed (ran: `id:999` ignored, password bcrypt-hashed, PATCH partial) |
| `Ability::check(self, Option<&U>, Args)` (`H/auth/policy.rs:158`) erased via `F: for<'a> Ability<U,&'a R,Mk>` for **sync and async** `#[policy]` fns | confirmed (ran: async `delete` on self → 403; missing record → 404) |
| `Auth<U>` extractor, `attempt(&str,&Password)` | confirmed (ran: POST `/admin/login` → 302 `/admin`) |
| `Request::authenticated()` (`H/auth/request.rs:46`), `Redirect::to(impl Into<String>)` (`H/http/redirect.rs:35`), `url::to(&str)->String` (`url.rs:81`) | confirmed (ran) |
| Session is shared with the host: Halogen's own StartSession plus the global session config | confirmed (ran: after logging in through `/admin/login`, a host web route sees `authenticated()==true`, `SESSION_DRIVER=database`) |
| `laravel::Error: From<serde_json::Error>` (report 4 left this open) | confirmed (compiled) |

## 3. Biggest unknown per spike that only running code can settle

- **S1.** The probe settles the server side. What's left is the **real-browser CSRF and cookie round trip**. Tests always send `Sec-Fetch-Site: same-origin`, so the XSRF-TOKEN cookie (set by Halogen's own `PreventRequestForgery`) going back as `X-XSRF-TOKEN` from `useForm`/`router` is not proven. Neither is a 419 on a stale token over plain HTTP.
  - Experiment: in a rsync'd copy of the host with `with_providers(Halogen::<User>::new())`, run `cargo run`.
  - Then `curl -c jar /admin/login`, and `curl -b jar -H 'X-XSRF-TOKEN: <urldecoded cookie>' -H 'Sec-Fetch-Site: cross-site' -X POST /admin/login`.
  - Expect a 302. Without the header, expect a 419.
- **S2.** Whether **React mounts at all** from the embedded `app.js` when `createInertiaApp({ resolve, serverHead:true })` runs without the `@inertiajs/vite` plugin. No report ran this in a browser.
  - Experiment: build `dist/` (one chunk). In the sandbox host, unset `PATH` to drop node, run `cargo run`, log in through `/admin/login`, and load `/admin` in headless Chrome (`chrome --headless --dump-dom`).
  - Expect the Dashboard component's markup inside `#app`, no requests to :5173, and no console errors.
- **S3.** Reads from a **GET query string** for list/filter. The probe cheated by sending a JSON body on GET.
  - `Query<T>` needs `#[laravel::query]` typed structs (`H/validation/query.rs:78`).
  - It is unknown whether `#[laravel::query]` accepts a dynamic `filters: Option<BTreeMap<String,String>>`, and whether `Request::parse` reads the query string on GET (UNVERIFIED).
  - Experiment: add `#[laravel::query] struct ListQuery { search: Option<String>, sort: Option<String>, page: Option<u64>, filters: Option<BTreeMap<String,String>> }` and run `GET /admin/api/users?search=ann&filters[id]=2&sort=name`. Check that it compiles and that the filter applies.

## 4. Gaps no report covered

1. **Crate feature setup (C1).** Halogen can't pick a DB driver without forcing one on the host. It needs:
   - CI that builds with `--features laravel-rust/database-postgres` (or a halogen `docs`/`ci` feature that forwards it),
   - `[package.metadata.docs.rs]` features,
   - `cargo publish` handling: verify fails without a driver.
2. **Head/title leak.** The global `head` prop gave `/admin` `<title>Laravel</title>`, the host's app name (seen in the probe output). Halogen has no per-panel title setup. Use `HeadConfig` or `Page::with_head` (UNVERIFIED).
3. **Host fallback on unknown `/admin/*` paths.** These hit the host's web fallback, which runs the host web stack and the host Inertia error page (`/admin/nope` → 404 via the host). Halogen should register its own `fallback` inside its prefix group. That registration is untested.
4. **Admin authorization (who may enter `/admin`).** Every report only checks "authenticated". There is no gate or `canAccessPanel` design, and no Gate API exists (report 5). Needs a `Halogen::authorize(|u| ..)` hook.
5. **GET list input parsing** (see S3 above). `Json<Map>` needs `Content-Type: application/json` (415 otherwise) and is wrong for GET.
6. **`Paginator` links.** `with_path` is needed or links point to the API URL. `.with_query_string()` was not run.
7. **Global `TrimStrings` and `ConvertEmptyStringsToNull` on JSON CRUD input** (report 1 risk). Not tested with `Rules`/`sometimes`: an empty password on PATCH becomes `null` and fails `required`.
8. **Dev loop.** How Vite `--watch` output reaches the host in debug, given `embed!` reads disk only if the absolute build path exists. No hot-file design exists.
9. **Version pinning.** laravel-rust 0.1.3 exists. Pin `=0.1.2` (report 6). Only report 6 raised this.