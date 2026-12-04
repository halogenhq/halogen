---
name: writing-laravel-rust-packages
description: Writes Laravel for Rust package code for the halogen crates — ServiceProvider, Registrar, panel route groups and middleware stacks, embedded views and assets, container services, config sections, console commands and migrations — using APIs verified against laravel-rust 0.2.x. Use when editing crates/halogen (panel.rs, routes.rs, http/**), adding package-level features, or when a framework API behaves unexpectedly.
---

# Writing Laravel for Rust Packages (Halogen)

Read the framework docs first: `packages.md`, `routing.md`, `middleware.md`, `inertia.md`, `container.md`. Get the docs path from `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`. When the docs are silent, read the source and rustdoc under `~/.cargo/registry/src/index.crates.io-*/laravel-rust*-<version>/`. Cite `file:line` when you rely on source.

## Hard rules

- **Never use `#[doc(hidden)]` items or `__`-prefixed items.** Examples are `Embedded::__new`, `CreateBuilder`, `Builder::__query`, and the `INTENDED` constant (write the `"url.intended"` session key instead).
- **The `halogen` crate must compile without a database driver.** Driver-free `sqlx` types (such as `sqlx::types::Json`, laravel-rust's JSON column type, on laravel-rust's `sqlx` version) are fine. The `database` feature without `database-postgres`/`mysql`/`sqlite` does not compile. Database code belongs in macro-generated code inside the host crate.
- **Keep the dependency named `laravel`.** `laravel::embed!` expands to `::laravel::…`, so never rename the dependency.
- **`laravel-rust` is a caret requirement** (`"0.2.0"`). Never pin it with `=`: that blocks hosts from upgrading.

## Provider and registration

```rust
impl<U: Authenticatable + Serialize> ServiceProvider for Panel<U> {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));                             // #[command] functions
        app.views().namespace("halogen", laravel::embed!("resources/views")); // view "halogen::app"
        app.routing().assets("halogen", ASSETS);                            // served at /vendor/halogen/*
        app.instance(self.clone());                                         // handlers take Inject<Panel<U>>
        let panel = self.clone();
        app.routing().routes(move |route| crate::routes::routes(route, &panel));
    }
}
```

- The host adds the provider with `.with_providers(|p| { p.add(panel()); })`. The app's own callbacks run after providers, so the app can override anything a provider registers.
- `boot(&self, &Container)` may return an error, which stops startup. Use it for drift checks.
- **Packages cannot register auth guards or mark auth pages.** `Registrar::auth` is `pub(crate)`. Use the host's session guard through `Auth<U>`, `Authenticated<U>` and `request.user::<U>()`.

## Panel routes: `routes()`, never `web()`

Under `web()`, panel routes inherit the host's Inertia middleware. Its version check then returns 409 on every visit, which turns into a reload loop. Instead, build the panel's own stack, in this exact order:

```rust
MiddlewareGroup::new()
    .with(EncryptCookies::except([COOKIE, SCHEME_COOKIE, SIDEBAR_COOKIE])) // the browser writes these in plain text
    .with(StartSession)                     // must run before Inertia: Inertia reads the session
    .with(SetLocale(panel.clone()))         // after the session, which holds the user; before anything that shows text
    .with(HandleAppearance(panel.branding.theme)) // the theme of the first page's `<html>`, from the cookie (D30)
    .with(inertia::middleware(HandleInertiaRequests(panel.clone())))
    .with(PageExpired(panel.clone()))       // wraps `PreventRequestForgery`; inside Inertia, which flashes its toast
    .with(panel.middleware.clone())         // the host's `Panel::middleware`
```

- Apply it with `route.prefix(path).middleware(stack).with_head(head).group(..)`. Nested groups add `Authenticate`, followed by the host's `Panel::auth_middleware`, and `RedirectIfAuthenticated`.
- The session and guard are global, so logging in on the panel also logs in on the host.
- `route.fallback(..)` inside the prefix group keeps unknown `/admin/*` paths out of the host's fallback.
- Register handlers as named fn items, not closures, so they appear in `route:list` and work with `route!()` and `Redirect::intended(handler, ())`. Generic handlers work: `resources::index::<U>`.
- Registering the same method and path twice is a startup error.

## Inertia from a package

- `inertia::Middleware` for the panel:
  - `root_view` → `page.view("halogen::app").render()`;
  - `version` → `Some(laravel::url::vendor_asset("halogen", "app.js"))`. Never leave it `None`: the default is the host's Vite hash.
  - `share` → `props! { panel, auth => … }`: the typed `schema::Panel` with the navigation the user may see, and `auth.user` as the typed `schema::PanelUser`, never the serialized model;
  - `configure` → `config.encrypt_history(..)`, on unless `Panel::without_history_encryption()`; `auth::logout` calls `inertia::clear_history()`;
  - `error_page` → `Some("Halogen/Error")`.
- Call `.without_ssr()` on every `inertia::render`: SSR belongs to the host.
- Flash a toast with `inertia::flash("toast", json!({ "type": "success" | "error", "message": … }))?`, then redirect.
- Validation errors from `?` are rendered by the framework:
  - an Inertia visit gets a redirect back with the error bag;
  - a request with `Accept: application/json` gets 422 `{ message, errors }`.

## Assets, views, head

- `embed!("dist")` reads files at compile time.
  - In debug builds with `APP_DEBUG`, it reads them from disk, so `vite build --watch` needs no Rust rebuild.
  - Dotfiles are skipped.
  - A missing directory is a compile error, which is why `dist/` is committed.
- `vendor_asset(ns, path)` appends `?id=<hash>`, which makes the response immutable-cacheable.
- A host file at `public/vendor/halogen/*` overrides the embedded one.
- Head: `Head::new().exact_title(brand).title_template("%s · Brand").robots([Robots::NoIndex, Robots::NoFollow])` with `RouteGroup::with_head`.

## Requests, auth, validation (gotchas found in the spike)

- **`Json<T>`** requires `#[laravel::input]` on `T`. `Json<serde_json::Map<String, Value>>` works for runtime-shaped input.
- **Typed body plus `Request`:** call `request.load_input().await?`, then `request.parse::<T>()`. Parse the typed struct with `Password` fields *first*, so passwords are scrubbed from the old input flashed back on errors.
- **Query strings:**
  - `Query<T>` needs a `#[laravel::query]` struct;
  - `request.uri().query()` gives the raw string, as used by `TableQuery::parse`.
- **Runtime validation:** `Rules::new().field(name, [Rule::…]).validate(&map).await?`.
  - `Rule::unique_in` needs `use laravel::validation::DatabaseRules` and `.ignore(Some(id))` on update.
  - `.sometimes(field)` is for partial updates.
- **`laravel::db::Value::from(x)`** triggers E0275. Use `let v: Value<'static> = x.into();` or pass `x` directly.
- **Login:**
  - `auth.validate(login, &password)` returns `Option<U>`; the field name comes from `U::LOGIN_FIELD`.
  - Check access, then `auth.login(&user).remember(r)`.
  - Throttle with `rate_limit::check/hit/clear(key, Limit::per_minute(5))`.
  - Return `InvalidInput::new().with(field, msg)` with `.into()`.
- **Policies are function items** that implement `laravel::auth::Ability`, sync or async. The resource macro calls them directly; the panel's access rule is erased into the crate-private `BoxAbility`. Call `.check(Some(user), record).await?.authorize()?` (403 with the policy's message) or `.allowed()`.
- **Guests on JSON or app-login routes:** delegate to `laravel::auth::Authenticate.handle(request, next)`. `auth::unauthenticated()` is not public.

## Config, commands, migrations

- **Config:** `#[derive(Section)]` with `#[env("HALOGEN_…", default = …)]`. Load it in `ServiceProvider::config` with `config.discover(env!("CARGO_CRATE_NAME"), env)`.
- **Commands:** `#[laravel::console::command("make:halogen-resource")]` functions, plus `app.discover(env!("CARGO_CRATE_NAME"))`. There is no stub API, so write files with `std::fs` and never overwrite without `--force`.
- **Migrations:** `laravel::db::migrations!(fn migrations = "database/migrations");` at module level, then `app.migrations().add(migrations())`, requires the `database` feature. Avoid it in `halogen`; prefer an install command that publishes migrations into the host.
