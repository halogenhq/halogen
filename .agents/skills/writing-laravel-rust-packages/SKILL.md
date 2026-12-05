---
name: writing-laravel-rust-packages
description: Writes Laravel for Rust package code for the halogen crates — ServiceProvider, Registrar, panel route groups and middleware stacks, Inertia from a package, embedded views and assets, container services, config sections, console commands and published migrations — using APIs verified against laravel-rust 0.2.x. Use when editing crates/halogen (panel.rs, routes.rs, http/**, console/**), adding package-level features, or when a framework API behaves unexpectedly.
---

# Writing Laravel for Rust packages (Halogen)

Read the framework's docs first: `packages.md`, `routing.md`, `middleware.md`, `inertia.md` and `container.md`, in the directory that `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` prints. When the docs are silent, read the source and rustdoc under `~/.cargo/registry/src/index.crates.io-*/laravel-rust*-<version>/`, and cite `file:line` when you rely on them.

## The rules in practice

`AGENTS.md` (Rules) sets the hard rules: no framework internals, a `halogen` crate that builds without a database driver, and a caret requirement on `laravel-rust`. In package code they mean:

- **Internals** are any `#[doc(hidden)]` or `__`-prefixed item, such as `Embedded::__new`, `CreateBuilder`, `Builder::__query` and `laravel::auth::unauthenticated`, and anything crate-private, such as the `INTENDED` constant: write the `"url.intended"` session key instead.
- **No driver:** the `database` feature without `database-postgres`, `database-mysql` or `database-sqlite` doesn't compile, so database code lives in what `#[halogen::resource]` and the other macros generate in the host crate. Rules that need the database, such as `Rule::unique(Post::slug).ignore(post.id)` through `laravel::validation::DatabaseRules`, and `halogen:doctor`'s inspection of a table through `schema()`, are generated there too.
- **Keep the dependency named `laravel`:** `laravel::embed!` expands to `::laravel::…`.

## The provider

`Panel<U>` is the service provider. Its `register` (`crates/halogen/src/panel.rs`):

```rust
fn register(&self, app: &mut Registrar) {
    let mut panel = self.with_plugins(Some(app.config()));                   // plugins, with their config sections
    // … the brand name defaults to `app.name`, from APP_NAME
    app.discover(env!("CARGO_CRATE_NAME"));                                  // #[command] functions
    app.views().namespace("halogen", laravel::embed!("resources/views"));    // view "halogen::app"
    app.routing().assets("halogen", ASSETS);                                 // embed!("dist"), for vendor_asset's ?id=
    app.routing().routes(crate::routes::assets);                             // the bundle at /vendor/halogen/*
    app.instance(panel.clone());                                             // handlers take Inject<Panel<U>>
    app.instance(PanelFiles::of(&panel));                                    // the disks that `halogen:prune` cleans
    app.instance(PanelDoctor::of(&panel));                                   // the checks of `halogen:doctor` and `/ready`
    // … the database notifications' store; then, unless the panel fails its boot check, each plugin's
    // embedded asset module at /vendor/{namespace}/* and the routes, behind the Content Security Policy
    app.routing().routes(move |route| crate::routes::routes(route, &routed));
}
```

- The host adds it with `.with_providers(|providers| { providers.add(panel()); })`. The application's own callbacks run after the providers', so the application can override what a provider registers.
- `boot(&self, &Container)` may return an error, which stops startup. The panel's boot check runs there and reports every problem at once, those that need the final configuration included, such as a files disk or a host theme missing from the public directory; a panel that fails it registers no routes.
- `HalogenServiceProvider` registers only the commands, so an application can run `halogen:install` before it has a panel.
- **A package can't register auth guards or mark auth pages:** the `Registrar`'s auth configuration is crate-private. Halogen uses the host's session guard through `Auth<U>`, `Authenticated<U>` and `request.user::<U>()`, and the session and guard are global, so logging in to the panel also logs in to the host.

## Panel routes: `routes()`, never `web()`

Under `web()`, the panel's routes would inherit the host's Inertia middleware, whose version check answers 409 on every visit and loops. The panel builds its own stack instead, in this order (`crates/halogen/src/routes.rs`):

```rust
MiddlewareGroup::new()
    .with(compression())                    // tower-http's CompressionLayer through `layer`, without CSV
    .with(EncryptCookies::except([COOKIE, SCHEME_COOKIE, SIDEBAR_COOKIE])) // the browser writes these in plain text
    .with(StartSession)                     // before Inertia, which reads the session
    .with(SetLocale(panel.clone()))         // the locale and the time zone, after the session, which holds the user,
                                            // and before anything that shows text or a date
    .with(HandleAppearance(panel.branding.theme)) // the first page's theme, from the cookies (D30)
    .with(inertia::middleware(HandleInertiaRequests(panel.clone())))
    .with(PageExpired(panel.clone()))       // wraps `PreventRequestForgery`; inside Inertia, which flashes its toast
    .with(panel.middleware.clone())         // `SendContentSecurityPolicy`, then the host's `Panel::middleware`
```

- Apply it with `route.prefix(panel.path).middleware(web).with_head(head).group(..)`. Nested groups add `RedirectIfAuthenticated` for guests, and `Authenticate` with the host's `Panel::auth_middleware`, then `RequireVerifiedEmail` for the panel's pages.
- `SetLocale` keeps the request's locale and time zone (`Panel::timezone`, `timezone_using`) in the request's context, through `i18n::set_locale` and `i18n::set_timezone`, where handlers, builders and the jobs the request dispatches read them.
- The saves that validate as the user types, a resource's `store` and `update` and a relation manager's `store`, add `HandlePrecognitiveRequests` (`http/precognition.rs`), which marks a Precognition request and throttles it. A live field's `POST {resource}/form-state` (`http/handlers/form_states.rs`) takes the same throttle, `precognition::throttle()`, and authorizes the request as the page's save, writing nothing.
- Two routes sit outside the stack, with only a throttle: `POST {panel}/csp-reports`, when the policy reports to the panel, with a body limit too, since browsers send reports without the page's cookies or CSRF token; and `GET {panel}/ready` with `Panel::readiness_route()`, which answers a deploy's probe with the doctor's checks.
- `route.fallback(..)` inside the prefix group keeps unknown `/admin/*` paths out of the host's fallback.
- Register handlers as named fn items, not closures, so that they show in `route:list` and work with `route!()` and `Redirect::intended(handler, ())`. Generic handlers work: `resources::index::<U>`.
- Registering the same method and path twice is a startup error.

## Inertia from a package

`HandleInertiaRequests` (`crates/halogen/src/http/middleware/handle_inertia_requests.rs`) implements `inertia::Middleware`:

- `root_view` renders `halogen::app` with the theme's class, the page's stylesheet (`Branding::stylesheet`), the branding's head and the asset modules' import map. The view links Halogen's `fonts.css`, then the stylesheet, which is Halogen's `app.css` or, with `Panel::theme`, the host's theme in its place, then the branding's nonced `<style>` with the colors and fonts that override the tokens.
- `version` folds the content hashes of `app.js`, `fonts.css` and the page's stylesheet, `app.css` or the host's theme, with the version of each asset module. `laravel::url::vendor_asset` puts the bundle's hashes in its URLs; the host's theme and a host's asset module are files of the public directory, which Halogen hashes itself and links at `?id=<hash>`. A deploy that changes any of them reloads open pages. Never leave the version `None`: the default is the host's Vite hash.
- `share` runs on every request, partial reloads and polls included, before the handler and before `Authenticate`. It gives `panel`, the typed `schema::Panel` as nested props, its `locale` and `timezone` among them; `translations`, a `once` prop per locale and catalog; `auth.user`, the typed `schema::PanelUser`, never the serialized model; and the badges and the database notifications when the panel has them. The panel's access rule runs once per request through `panel_access` (`http/middleware/authenticate.rs`), which `share` asks first and `Authenticate` reuses.
- `configure` encrypts history unless `Panel::without_history_encryption()`; `auth::logout` calls `inertia::clear_history()`.
- `error_page` is `Some("Halogen/Error")`.

A request computes only the props that its visit asks for (D33), so a partial reload such as the bell's runs no other prop's queries:

- **Closures:** every prop that reads more than the panel and the user is `inertia::lazy`, `optional` or `defer`, in `share` and in the pages' handlers alike. What authorizes the page, such as the record of an edit page or the list's `view_any`, still runs in the handler, so that a partial reload of a page the user may not see fails too.
- **One value for several props:** props that read one value, such as the list's `records`, `can` and `recordUrls`, share it through `http::memo::once`, over the framework's `laravel::once_for`, which a request computes once even when the props resolve together.
- **`once` props:** the browser keeps the sidebar's `panel.navigation` and `panel.userMenu` under `navigation::key`, a hash of the user's attributes, the locale, the catalog and the application's run. It keeps a resource's schema under a hash of `resources::visible_schema`, what the user may see without the relationship filters' options, which the list, the create and the record pages share. Never put records in a `once` prop: they change between visits. The list sends its relationship filters' options in a `filters` prop of their own, which each full visit reads again and the records' partial reloads leave out.

Call `.without_ssr()` on every `inertia::render`: SSR belongs to the host. Flash a toast with `inertia::flash("toast", ..)`, then redirect. A validation error from `?` redirects an Inertia visit back with the error bag, and answers a request that accepts JSON with 422 `{ message, errors }`.

## Assets, views and the head

- `embed!` reads files at compile time and skips dotfiles. With `APP_DEBUG` on, it reads them from disk while the directory exists, so `vite build --watch` needs no Rust rebuild. A missing directory is a compile error, which is one reason `dist/` is committed.
- `vendor_asset(namespace, path)` appends `?id=<hash>`, and the framework's asset route sends a file `immutable` only at that hash. The bundle's chunks import each other by hashed names without it, so the panel serves `/vendor/halogen/*` through a route of its own (`routes::assets`, `http/handlers/assets.rs`), which answers before the framework's asset route: every file of `assets/` is `immutable`, the others only at their `?id=`, and all of it is compressed. The `halogen` namespace stays registered for `vendor_asset`, and the route reads `dist` from disk as `embed!` does. A host file at `public/vendor/halogen/*` doesn't replace the embedded one.
- A host's theme (`Panel::theme`, `branding.rs`'s `HostTheme`) is a path of the public directory. The builder refuses a URL that isn't one, the boot refuses a file that isn't there, and the hash is read once, or on each request in a debug build, so a rebuilt theme reloads open pages during development too.
- Wrap a tower layer as middleware with `laravel::http::layer`, as `compression()` (`http/middleware/mod.rs`) does with tower-http's `CompressionLayer`. Its predicate excludes `text/csv`, so a streamed export goes out as it comes.
- The head is `Head::new().exact_title(brand).title_template("%s · Brand").robots([Robots::NoIndex, Robots::NoFollow])`, set with `RouteGroup::with_head`.

## Requests, validation and auth

- **Bodies:** `Json<T>` needs `#[laravel::input]` on `T`; `Json<Map<String, Value>>` takes runtime-shaped input. To read a typed body and the `Request` both, call `request.load_input().await?`, then `request.parse::<T>()`. Parse a struct with `Password` fields first, so that the passwords are scrubbed from the old input flashed back on an error.
- **Query strings:** `Query<T>` needs a `#[laravel::query]` struct; `request.uri().query()` gives the raw string for runtime-shaped queries, such as a table's.
- **Runtime validation:** `Rules::new().field(name, [Rule::…]).validate(&map).await?`, with `.sometimes(name)` for a partial update and `InvalidInput::new().with(field, message)` for an error of your own.
- **`laravel::db::Value::from(x)`** hits E0275. Write `let value: Value<'static> = x.into();` or pass `x` directly.
- **Login** (`http/handlers/auth.rs`): `auth.validate(login, &password)` returns `Option<U>`, with the field name from `U::LOGIN_FIELD`; check the panel's access, then `auth.login(&user).remember(remember)`. Throttle with `rate_limit::check`, `hit` and `clear` against a `Limit`.
- **Policies are function items** that implement `laravel::auth::Ability`, sync or async. The resource macro calls them directly, and the panel's access rule is erased into the crate-private `BoxAbility`. Call `.check(Some(user), record).await?` and then `.authorize()?` (403 with the policy's message) or `.allowed()`.
- **Guests** on JSON routes, or in an application without a login page, are rejected by delegating to `laravel::auth::Authenticate.handle(request, next)`.

## Config, commands and migrations

- **Config:** a section is a struct that derives `laravel::config::Section`, with `#[env("…", default = …)]` fields, loaded with `config.discover(env!("CARGO_CRATE_NAME"), env)`. A plugin's `Config` is one (`crates/halogen/docs/plugins.md`).
- **Commands:** `#[laravel::console::command("make:halogen-resource")]` functions, found by `app.discover(env!("CARGO_CRATE_NAME"))`. `halogen:doctor` and `halogen:prune` need the panel; `halogen:install`, `halogen:stubs` and the `make:halogen-*` generators, `make:halogen-theme` among them, sit behind the `generators` feature.
- **Generated files:** laravel-rust has no stub API, so the generators keep their templates in `console/stubs/*.stub` (`console/stubs.rs`), with `{{ key }}` values that they fill in. A generator prefers the application's copy in `stubs/halogen/`, which `halogen:stubs` writes. Files are written through `console/project.rs` with `std::fs`, never over an existing file without `--force`, and generated Rust is formatted with rustfmt and the application's `rustfmt.toml`. A generator that registers what it wrote edits the panel through `console/edit.rs`, as `make:halogen-theme` adds `.theme("/build/halogen/theme.css")`, and prints the line to add instead when it can't.
- **Migrations:** `laravel::db::migrations!` needs the `database` feature, so `halogen` registers none. A table the panel needs is written into the host as a migration of its own, as `halogen:install --notifications` does for the notifications table.
