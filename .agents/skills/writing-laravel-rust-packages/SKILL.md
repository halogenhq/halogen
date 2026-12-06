---
name: writing-laravel-rust-packages
description: Writes Laravel for Rust package code for the halogen crates — ServiceProvider, Registrar, the Renderer trait and the renderer crate (halogen-react) whose embedded bundle the panel serves, panel route groups and middleware stacks, the request's locale and time zone, Inertia from a package, embedded views and assets, the import map, host themes and typed asset modules, container services, config sections, console commands, generators with Halogen's and the renderer's stubs, and published migrations — using APIs verified against laravel-rust 0.2.x. Use when editing crates/halogen (panel.rs, renderer.rs, routes.rs, plugin.rs, branding.rs, http/**, console/**) or crates/halogen-react, adding package-level features, or when a framework API behaves unexpectedly.
---

# Writing Laravel for Rust packages (Halogen)

Start from the framework's docs: `packages.md`, `routing.md`, `middleware.md`, `inertia.md` and `container.md`, in the directory that `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` prints. When the docs are silent, read the source and rustdoc under `~/.cargo/registry/src/index.crates.io-*/laravel-rust*-<version>/`, and cite `file:line` whenever you rely on them.

## Hard rules in package code

`AGENTS.md` (Rules) forbids framework internals, requires that the `halogen` crate build without a database driver, keeps `laravel-rust` a caret requirement, and keeps every UI framework out of `halogen`. In package code that means:

- **No internals.** Never use a `#[doc(hidden)]` or `__`-prefixed item, such as `Embedded::__new`, `CreateBuilder`, `Builder::__query` or `laravel::auth::unauthenticated`, nor anything crate-private, such as the `INTENDED` constant or an `Embedded`'s directory: write the `"url.intended"` session key instead, and take a renderer's directory from `Renderer::DIST` (upstream ask U47).
- **No driver.** The `database` feature without `database-postgres`, `database-mysql` or `database-sqlite` doesn't compile. Database code therefore lives in what `#[halogen::resource]` and the other macros generate in the host crate. Rules that need the database are generated there too, such as `Rule::unique(Post::slug).ignore(post.id)` through `laravel::validation::DatabaseRules`, and `halogen:doctor`'s inspection of a table through `schema()`.
- **No framework.** `halogen` knows a renderer only through the `Renderer` trait. Its code, comments, stubs and tests name no UI framework, and `cargo tree -p halogen -e normal` has no `halogen-react`; the root `npm run check` greps for the words (`halogen-frontend`).
- **Keep the dependency named `laravel`.** `laravel::embed!` expands to `::laravel::…`.

## Renderers

A renderer is an npm package that builds a bundle and a Rust crate that embeds it and implements `halogen::Renderer` (`crates/halogen/src/renderer.rs`). v1's only one is `halogen-react` (`crates/halogen-react/src/lib.rs`), whose `React` declares:

| Item | `React`'s value | Read by |
|---|---|---|
| `ID` | `react` | boot errors, asset modules' target, the namespace `halogen-react` |
| `PATH` | `halogen_react::React` | `halogen:install`, which writes `.renderer::<halogen_react::React>()` |
| `PACKAGE`, `STYLESHEET` | `@halogenhq/react`, `@halogenhq/react/app.css` | `make:halogen-theme` |
| `SCHEMA` | `halogen::schema::VERSION`, as the crate compiled | the boot check |
| `ASSETS`, `DIST` | `laravel::embed!("dist")`, `concat!(env!("CARGO_MANIFEST_DIR"), "/dist")` | the bundle's route |
| `SHARED_MODULES` | `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react`, `@halogenhq/react`, each to its `runtime/*.js` entry | the import map |
| `EXTENSION`, `STUBS` | `tsx`, the contract's stubs from `crates/halogen-react/stubs/` | the generators |

- **The choice.** `Panel::renderer::<R>()` erases `R` into the crate-private `PanelRenderer` (`PanelRenderer::of::<R>()`), so the panel stays generic over its user alone. The boot check fails, naming the panel, without a renderer, when `R::SCHEMA` isn't the schema's version, and when the bundle lacks a contract file (`app.js`, `app.css`, `fonts.css`, `manifest.json`) or a shared module's entry; the problems join the single boot report.
- **The crate.** `halogen-react` depends on `halogen` with `default-features = false` and on `laravel-rust`, and ships `src`, `dist` and `stubs`. Its `tests/conforms.rs` runs `halogen::testing::assert_renderer_conforms::<React>()`, which checks the schema version, the bundle's files and manifest, every shared entry (Halogen's and the renderer's) in the bundle and the manifest, every contract stub, that `STYLESHEET` is a file of `PACKAGE`, and that the ID is a plain name.
- **The fixture renderer.** `halogen`'s own tests boot panels with a renderer over a static bundle in `crates/halogen/tests/support/renderer/` (empty modules for each contract file and shared entry, an `app.css`, a manifest, and stubs), which proves the crate assumes nothing of React. It is a fixture of the contract, never offered to hosts.

## The providers

`Panel<U>` is the service provider. Its `register` (`crates/halogen/src/panel.rs`) reads:

```rust
fn register(&self, app: &mut Registrar) {
    let mut panel = self.with_plugins(Some(app.config()));                   // plugins, with their config sections
    // … the brand name defaults to `app.name`, from APP_NAME
    app.discover(env!("CARGO_CRATE_NAME"));                                  // #[command] functions
    app.views().namespace("halogen", laravel::embed!("resources/views"));    // view "halogen::app"
    if let Some(renderer) = panel.renderer {
        app.instance(renderer);                                              // the generators' PanelRenderer
    }
    app.instance(panel.clone());                                             // handlers take Inject<Panel<U>>
    app.instance(PanelFiles::of(&panel));                                    // the disks that `halogen:prune` cleans
    app.instance(PanelDoctor::of(&panel));                                   // the checks of `halogen:doctor` and `/ready`
    // … the database notifications' store. A panel that fails its boot check stops here and registers no
    // routes, which could collide.
    if let Some(renderer) = panel.renderer {
        app.routing().assets(&renderer.namespace(), renderer.assets());     // "halogen-react", for vendor_asset's ?id=
        app.routing().routes(renderer.routes);                               // the bundle at /vendor/halogen-react/*
    }
    // … each loaded embedded asset module at /vendor/{namespace}/*, then the panel's routes, with
    // `SendContentSecurityPolicy` in front of the host's `Panel::middleware`.
    app.routing().routes(move |route| crate::routes::routes(route, &routed));
}
```

- The host adds the panel with `.with_providers(|providers| { providers.add(panel()); })`. The application's own callbacks run after the providers', so the application can override what a provider registers.
- `boot(&self, &Container)` may return an error, which stops startup. The panel's boot check (`boot.rs`, `check_with`) runs there with the final configuration and reports every problem at once: what the builders noted, the renderer, slugs, resources missing for relationships, the locale's and the catalogs' messages, each plugin's components against its modules, and the files that only the configuration locates, such as a files disk that isn't private or a theme or asset module missing from the public directory.
- `HalogenServiceProvider::<R>::new()` registers only the commands, with `R` as their `PanelRenderer`, so an application can run `halogen:install` and the generators before it has a panel. The installer must know the renderer before a panel exists, which is why the provider carries it rather than a `--renderer` flag.
- A package can't register auth guards or mark auth pages: the `Registrar`'s auth configuration is crate-private. Halogen uses the host's session guard through `Auth<U>`, `Authenticated<U>` and `request.user::<U>()`. The session and the guard are global, so logging in to the panel also logs in to the host.

## Panel routes: `routes()`, never `web()`

Under `web()` the panel's routes would inherit the host's Inertia middleware, whose version check answers 409 on every visit and loops. The panel builds its own stack instead, in this order (`crates/halogen/src/routes.rs`):

```rust
MiddlewareGroup::new()
    .with(compression())                    // tower-http's CompressionLayer through `layer`, without text/csv
    .with(EncryptCookies::except([COOKIE, SCHEME_COOKIE, SIDEBAR_COOKIE])) // the browser writes these in plain text
    .with(StartSession)                     // before Inertia, which reads the session
    .with(SetLocale(panel.clone()))         // the locale and the time zone: after the session, which holds the user,
                                            // and before anything that shows text or a date
    .with(HandleAppearance(panel.branding.theme)) // the first page's theme, from the cookies (D30)
    .with(inertia::middleware(HandleInertiaRequests(panel.clone())))
    .with(PageExpired(panel.clone()))       // wraps `PreventRequestForgery`; inside Inertia, which flashes its toast
    .with(panel.middleware.clone())         // `SendContentSecurityPolicy`, then the host's `Panel::middleware`
```

- Apply it with `route.prefix(panel.path).middleware(web).with_head(head).group(..)`. Nested groups add `RedirectIfAuthenticated` for the guest pages, and `Authenticate` with the host's `Panel::auth_middleware`, then `RequireVerifiedEmail`, for the panel's pages.
- The saves that validate as the user types (a resource's `store` and `update`, a relation manager's `store` and `update`) add `HandlePrecognitiveRequests` (`http/precognition.rs`), which marks a Precognition request and throttles it.
- A live field's `POST {resource}/form-state` (`http/handlers/form_states.rs`) shares that budget through `precognition::throttle()`. It authorizes the request as the page's save, the create or the update of the record, runs the field's `after_state_updated` and writes nothing.
- A page's header action, a schema page's or a custom page's, runs at `POST {panel}/{slug}/actions/{action}` (`http/handlers/page_action_runs.rs`), under the page's policy or `authorize` and the action's own, with its modal, Precognition, rate limit and result.
- Two routes sit outside the stack, behind a throttle only. `POST {panel}/csp-reports` exists when the policy reports to the panel, with a body limit too, because browsers send reports without the page's cookies or CSRF token. `GET {panel}/ready` exists with `Panel::readiness_route()` and answers a deploy's probe with the doctor's checks.
- `route.fallback(..)` inside the panel's group keeps unknown `/admin/*` paths out of the host's fallback.
- Register handlers as named fn items, never closures, so they show in `route:list` and work with `route!()` and `Redirect::intended(handler, ())`. Generic handlers work: `resources::index::<U>`, `assets::show::<R>`.
- Registering the same method and path twice is a startup error.

## The request's locale and time zone

`SetLocale` resolves the locale (`Panel::locale`, `locale_using`) and the time zone (`Panel::timezone`, `timezone_using`) and stores both in the request's hidden context through `i18n::set_locale` and `i18n::set_timezone` (`laravel::context::add_hidden`).

- Halogen's handlers and builders read them with the crate's `i18n::locale()` and `i18n::timezone()`; host code reads the zone with the public `halogen::i18n::timezone()`. Never read the machine's zone or the browser's.
- A job that the request dispatches, such as a queued export, inherits the context, so it writes in the request's zone. Outside a panel request, as in a console command, the zone is UTC.
- `share` sends both to the renderer as `panel.locale` and `panel.timezone`.

## Inertia from a package

`HandleInertiaRequests` (`crates/halogen/src/http/middleware/handle_inertia_requests.rs`) implements `inertia::Middleware`:

- `root_view` renders `halogen::app` with the theme's class, the renderer's `fonts.css`, the page's stylesheet (`Branding::stylesheet`: the renderer's `app.css`, or with `Panel::theme` the host's theme in its place), the branding's nonced `<style>` with the colors and fonts that override the tokens, the asset modules' import map and preloads (`plugin::head`), the shell's first paint for the page's `PageComponent`, and the renderer's `app.js`. A panel without a renderer fails its boot, so the view never renders without one.
- `version` folds together the content hashes of the renderer's `app.js` and `fonts.css` and of the page's stylesheet (`app.css` or the host's theme), plus the version of each loaded asset module. `laravel::url::vendor_asset` puts the bundle's hashes in its URLs; the host's theme and a host's asset module are files of the public directory, which Halogen hashes itself and links at `?id=<hash>`. A deploy that changes any of them reloads open pages. Never leave the version `None`: the default is the host's Vite hash.
- **Pages and props are typed.** Every handler renders through `halogen_schema::PageComponent`, whose variants serialize as `Halogen/Dashboard`, `Halogen/Resources/Index` and the rest, and each page's props are a type of `halogen_schema::props` that ts-rs exports into `packages/core/src/schema.gen.ts`. A prop built lazily still declares its key and type there. `halogen::testing` reads every page into its props type with unknown fields denied, so a renamed key fails the demo's tests. A page that is new adds its variant and its props type.
- `share` runs on every request, partial reloads and polls included, before the handler and before `Authenticate`. It gives `SharedProps`:
  - `panel`, the typed `schema::Panel` as nested props, with `locale`, `timezone` and the asset modules' URLs among them;
  - `translations`, a `once` prop per locale and catalog version;
  - `auth.user`, the typed `schema::PanelUser`, never the serialized model;
  - the navigation badges and the database notifications when the panel has them.
- The panel's access rule runs once per request through `panel_access` (`http/middleware/authenticate.rs`), which `share` asks first and `Authenticate` reuses. Only a user the panel admits gets the user's data.
- `configure` encrypts history unless `Panel::without_history_encryption()`; `auth::logout` calls `inertia::clear_history()`.
- `error_page` is `Some("Halogen/Error")`.

A request computes only the props that its visit asks for (D33), so a partial reload such as the bell's runs no other prop's queries:

- **Closures.** Every prop that reads more than the panel and the user is `inertia::lazy`, `optional` or `defer`, in `share` and in the pages' handlers alike. What authorizes the page, such as an edit page's record or the list's `view_any`, still runs in the handler, so a partial reload of a page the user may not see fails too.
- **One value for several props.** Props that read one value, such as the list's `records`, `can` and `recordUrls`, share it through `http::memo::once`, built on the framework's `laravel::once_for`, which a request computes once even when the props resolve together.
- **`once` props.** The browser keeps the sidebar's `panel.navigation` and `panel.userMenu` under `navigation::key`, a hash of the panel's path, the user's attributes, the locale, the catalog's version and the application's run. It keeps a resource's schema under a hash of `resources::visible_schema`, what the user may see without the relationship filters' options, which the list, the create page and the record pages share. Never put records in a `once` prop: they change between visits. The list sends its relationship filters' options in a `filters` prop of their own, which each full visit reads again and the records' partial reloads leave out.

Call `.without_ssr()` on every `inertia::render`: SSR belongs to the host. Flash a toast with `inertia::flash("toast", ..)`, then redirect. A validation error from `?` redirects an Inertia visit back with the error bag, and answers a request that accepts JSON with 422 `{ message, errors }`.

## Assets, themes, views and the head

- **`embed!`** reads files at compile time and skips dotfiles. With `APP_DEBUG` on it reads them from disk while the directory exists, so a watching build needs no Rust rebuild. A missing directory is a compile error, which is one reason a renderer's `dist/` is committed.
- **The renderer's bundle route.** `vendor_asset(namespace, path)` appends `?id=<hash>`, and the framework's asset route sends a file `immutable` only at that hash (U27). The bundle's chunks import each other by hashed names without `?id=`, so the panel serves `/vendor/halogen-{id}/{*path}` through its own route, `routes::assets::<R>` with `http/handlers/assets.rs`'s `show::<R>`, which answers before the framework's: every file of `assets/` is `immutable`, the others only at their `?id=`, and everything is compressed. The namespace `halogen-{id}` stays registered with `routing().assets()` for `vendor_asset`. With `APP_DEBUG` on, the route reads the file from `R::DIST` while the directory exists, as `embed!` does, since an `Embedded`'s directory is crate-private. A plain path is required, and a host file at `public/vendor/halogen-react/*` doesn't replace the embedded one.
- **Host themes.** `Panel::theme` takes a path of the public directory (`branding.rs`, `HostTheme`). The builder refuses a URL that isn't one, the boot refuses a file that isn't there, and the hash is read once, or on every request in debug mode, so a rebuilt theme reloads open pages during development too.
- **Asset modules** are typed by their target (`plugin.rs`): `AssetModule::new::<T>(url)`, a file of the public directory hashed like the theme, or `AssetModule::embedded::<T>(namespace, files, path)`, a plugin's embedded files registered at `/vendor/{namespace}/*`, where `T` is a renderer or `halogen::CustomElements` (`custom_elements.rs`). `.components([..])` and `.pages([..])` list what a module registers. The panel loads its renderer's modules and every custom-element module, and leaves out a plugin's module for another renderer, since a plugin may ship one per renderer it supports; a host module for another renderer fails the boot. An embedded namespace may not be `halogen` or any `halogen-{id}`.
- **The import map.** `plugin::head` writes the import map, which must precede every module script, and a `modulepreload` for each loaded module. Halogen owns its neutral half, `SHARED_MODULES` in `plugin.rs` (`@halogenhq/core`, `@halogenhq/core/registry` and `@inertiajs/core`, at `runtime/halogen-core.js`, `runtime/halogen-core-registry.js` and `runtime/inertia-core.js`), which every renderer's bundle provides; the renderer adds its own `SHARED_MODULES`. Each resolves to the entry's URL in the renderer's namespace, so a host's module shares the panel's core, registry, Inertia router and framework. Each module's relative imports map to their content hashes, which join the Inertia version.
- **Tower layers.** Wrap a tower layer as middleware with `laravel::http::layer`, as `compression()` (`http/middleware/mod.rs`) wraps tower-http's `CompressionLayer`. Its predicate excludes `text/csv`, so a streamed export goes out as it is produced.
- **The head** is `Head::new().exact_title(brand).title_template("%s · Brand").robots([Robots::NoIndex, Robots::NoFollow])`, set with `RouteGroup::with_head`.

## Requests, validation and auth

- **Bodies.** `Json<T>` needs `#[laravel::input]` on `T`; `Json<Map<String, Value>>` takes runtime-shaped input. To read a typed body and the `Request` both, call `request.load_input().await?`, then `request.parse::<T>()`. Parse a struct with `Password` fields first, so the passwords are scrubbed from the old input flashed back on an error.
- **Query strings.** `Query<T>` needs a `#[laravel::query]` struct; `request.uri().query()` gives the raw string for runtime-shaped queries, such as a table's.
- **Runtime validation.** `Rules::new().field(name, [Rule::…]).validate(&map).await?`, with `.sometimes(name)` for a partial update and `InvalidInput::new().with(field, message)` for an error of your own.
- **`laravel::db::Value::from(x)`** hits E0275. Write `let value: Value<'static> = x.into();` or pass `x` directly.
- **Login** (`http/handlers/auth.rs`). `auth.validate(login, &password)` returns `Option<U>`, with the field name from `U::LOGIN_FIELD`. Check the panel's access, then `auth.login(&user).remember(remember)`. Throttle with `rate_limit::check`, `hit` and `clear` against a `Limit`.
- **Policies are function items** that implement `laravel::auth::Ability`, sync or async. The resource macro calls them directly, and the panel's access rule is erased into the crate-private `BoxAbility`. Call `.check(Some(user), record).await?`, then `.authorize()?` (403 with the policy's message) or `.allowed()`.
- **Guests** on JSON routes, or in an application without a login page, are rejected by delegating to `laravel::auth::Authenticate.handle(request, next)`.

## Config, commands, generators and migrations

- **Config.** A section is a struct that derives `laravel::config::Section`, with `#[env("…", default = …)]` fields, loaded with `config.discover(env!("CARGO_CRATE_NAME"), env)`. A plugin's `Config` is one (`crates/halogen/docs/plugins.md`).
- **Commands** are `#[laravel::console::command("make:halogen-resource")]` functions, found by `app.discover(env!("CARGO_CRATE_NAME"))`. `halogen:doctor` and `halogen:prune` need the panel. `halogen:install`, `halogen:stubs` and the `make:halogen-*` generators sit behind the `generators` feature, and a generator that writes frontend code takes `Inject<PanelRenderer>`: the panel's renderer, or `R` of `HalogenServiceProvider::<R>`. No generator takes a framework flag; `--element` chooses the framework-free kind.
- **Templates.** laravel-rust has no stub API, so the generators keep their templates as `*.stub` files with `{{ key }}` values that they fill in (`console/stubs.rs`). Halogen's own are in `crates/halogen/src/console/stubs/`: the Rust stubs and the custom elements' `element.{field,column,entry,widget,hook,page}.js.stub`, which name no framework. A renderer's are its `STUBS`, by the contract's names (`component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config`, `theme.css`), in `crates/halogen-react/stubs/` for React. A generator prefers the application's copy in `stubs/halogen/`, which `halogen:stubs` writes for both, a component's and a page's in the renderer's `EXTENSION`.
- **What the generators write.** `make:halogen-component` writes `resources/js/halogen/components/{kebab}.{ext}` and its loader's line in `resources/js/halogen-extensions.ts`, and when it creates that module, prints the Vite config that builds it from the renderer's stub, with every specifier of the import map, Halogen's and the renderer's, filled in as external so they can't drift; with `--element` it writes a custom element and registers it in `public/halogen/elements.js`. `make:halogen-page Name --custom` writes a `CustomPage` and its component, `make:halogen-plugin` the plugin's embedded module for the renderer or, with `--element`, as custom elements, `make:halogen-theme` `@import '{STYLESHEET}'` and the install line of `PACKAGE`, and `halogen:install` `.renderer::<{PATH}>()` in the panel that its `panel_boots` test boots.
- **Writing files.** Generators write through `console/project.rs` with `std::fs`, never over an existing file without `--force`, and format generated Rust with rustfmt and the application's `rustfmt.toml`.
- **Registering what was written.** A generator that registers its output edits the host's source through `console/edit.rs`, as `make:halogen-theme` adds `.theme("/build/halogen/theme.css")` to the panel. When the file isn't laid out as expected, it prints the line to add instead of guessing.
- **The bundled agent skill.** `crates/halogen/resources/agents/halogen/SKILL.md` ships in the crate, and `halogen:install --agents` writes it to the host's `.agents/skills/halogen/`, with the hidden lines of its Rust samples removed and the `scripts/docs-path.sh` that finds the installed Halogen's docs. Those samples compile as doctests in the demo (`cargo test -p halogen-demo --doc`).
- **Migrations.** `laravel::db::migrations!` needs the `database` feature, so `halogen` registers none. A table the panel needs is written into the host as a migration of its own, as `halogen:install --notifications` does for the notifications table.
