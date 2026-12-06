---
name: writing-laravel-rust-packages
description: Writes Laravel for Rust package code for the halogen crates — the panel's ServiceProvider and HalogenServiceProvider, the Registrar, the Renderer trait and the renderer crate (halogen-react) whose embedded bundle the panel serves, panel route groups and middleware stacks, the request's locale and time zone, Inertia from a package with typed pages and props, embedded views and assets, the import map, host themes and asset modules typed by target, container services, config sections, console commands, generators that write from Halogen's and the renderer's stubs, and published migrations — with APIs verified against laravel-rust 0.2.x. Use when editing crates/halogen (panel.rs, renderer.rs, routes.rs, plugin.rs, branding.rs, http/**, console/**) or crates/halogen-react, adding a package-level feature, or when a framework API behaves unexpectedly.
---

# Writing Laravel for Rust packages (Halogen)

Halogen is a Laravel for Rust package: the `halogen` crate registers a panel into a host application through a service provider, and a renderer crate, `halogen-react` in v1, embeds the bundle that draws it. This skill covers the package side of that: providers, renderers, routes and middleware, Inertia, assets, requests, commands and generators.

Begin with the framework's own docs, `packages.md`, `routing.md`, `middleware.md`, `inertia.md` and `container.md`, in the directory that `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` prints. Where they say nothing, read the source and rustdoc under `~/.cargo/registry/src/index.crates.io-*/laravel-rust*-<version>/`, and cite the `file:line` that you rely on.

## Rules for package code

`AGENTS.md` (Rules) bans framework internals, has the `halogen` crate build without a database driver, keeps `laravel-rust` a caret requirement, and keeps every UI framework out of `halogen`. For package code, that comes down to four rules:

- **No internals.** Never touch a `#[doc(hidden)]` or `__`-prefixed item, such as `Embedded::__new`, `CreateBuilder`, `Builder::__query` or `laravel::auth::unauthenticated`, or anything crate-private, such as the `INTENDED` constant or an `Embedded`'s directory. Write the `"url.intended"` session key yourself, and take a renderer's directory from `Renderer::DIST` (upstream ask U47).
- **No driver.** The `database` feature doesn't compile without `database-postgres`, `database-mysql` or `database-sqlite`, so database code lives in what `#[halogen::resource]` and the other macros generate in the host crate. Rules that need the database are generated there too, such as `Rule::unique(Post::slug).ignore(post.id)` through `laravel::validation::DatabaseRules`, and so is `halogen:doctor`'s inspection of a table through `schema()`.
- **No framework.** `halogen` knows a renderer only through the `Renderer` trait. Its code, comments, stubs and tests name no UI framework, and `cargo tree -p halogen -e normal` shows no `halogen-react`; the root `npm run check` greps for the words (`halogen-frontend`).
- **The dependency is named `laravel`.** `laravel::embed!` expands to `::laravel::…`, so renaming it breaks the macro.

## The providers

`Panel<U>` is a service provider. Its `register` (`crates/halogen/src/panel.rs`) reads:

```rust
fn register(&self, app: &mut Registrar) {
    let mut panel = self.with_plugins(Some(app.config()));                   // the plugins, with their config sections
    // … the brand's name defaults to `app.name`, from APP_NAME
    app.discover(env!("CARGO_CRATE_NAME"));                                  // the #[command] functions
    app.views().namespace("halogen", laravel::embed!("resources/views"));    // the view "halogen::app"
    if let Some(renderer) = panel.renderer {
        app.instance(renderer);                                              // the PanelRenderer that generators inject
    }
    app.instance(panel.clone());                                             // handlers take Inject<Panel<U>>
    app.instance(PanelFiles::of(&panel));                                    // the disks that `halogen:prune` cleans
    app.instance(PanelDoctor::of(&panel));                                   // the checks of `halogen:doctor` and `/ready`
    // … the database notifications' store. A panel that fails its boot check returns here and registers no
    // routes, which could collide.
    if let Some(renderer) = panel.renderer {
        app.routing().assets(&renderer.namespace(), renderer.assets());     // "halogen-react", for vendor_asset's ?id=
        app.routing().routes(renderer.routes);                               // the bundle at /vendor/halogen-react/*
    }
    // … each loaded embedded asset module at /vendor/{namespace}/*, then the panel's routes, with
    // `SendContentSecurityPolicy` ahead of the host's `Panel::middleware`.
    app.routing().routes(move |route| crate::routes::routes(route, &routed));
}
```

- A host adds the panel with `.with_providers(|providers| { providers.add(panel()); })`. The application's own callbacks run after the providers', so the application can override what a provider registers.
- `boot(&self, &Container)` may return an error, which stops startup. The panel's boot check (`boot.rs`, `check_with`) runs there against the final configuration and reports every problem at once: what the builders noted, the renderer, slugs, those of the login pages among them, resources missing for relationships, the locale's and the catalogs' messages, each plugin's components against its modules, and the files that only the configuration locates, such as a files disk that isn't private, or a theme or an asset module missing from the public directory.
- `HalogenServiceProvider::<R>::new()` registers the commands alone, with `R` as their `PanelRenderer`, so that an application runs `halogen:install` and the generators before it has a panel. The installer has to know the renderer before any panel exists, which is why the provider carries it rather than a `--renderer` flag. Once the panel is registered, it registers the same commands with its own renderer.
- A package can't register auth guards or mark auth pages, since the `Registrar`'s auth configuration is crate-private. Halogen uses the host's session guard through `Auth<U>`, `Authenticated<U>` and `request.user::<U>()`. The session and the guard are global, so logging in to the panel logs in to the host as well.

## Renderers

A renderer is an npm package that builds a bundle, and a Rust crate that embeds the bundle and implements `halogen::Renderer` (`crates/halogen/src/renderer.rs`). v1 has one, `halogen-react` (`crates/halogen-react/src/lib.rs`), and its `React` declares:

| Item | `React`'s value | Who reads it |
|---|---|---|
| `ID` | `react` | Boot errors, the target of asset modules, the namespace `halogen-react` |
| `PATH` | `halogen_react::React` | `halogen:install`, which writes `.renderer::<halogen_react::React>()` into the panel |
| `PACKAGE`, `STYLESHEET` | `@halogenhq/react` and its `@halogenhq/react/app.css` | `make:halogen-theme`, which prints the install line of the one and imports the other |
| `SCHEMA` | `halogen::schema::VERSION`, as the crate compiled it | The boot check |
| `ASSETS`, `DIST` | `laravel::embed!("dist")`, `concat!(env!("CARGO_MANIFEST_DIR"), "/dist")` | The bundle's route |
| `SHARED_MODULES` | `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react` and `@halogenhq/react`, each to its `runtime/*.js` entry | The import map |
| `EXTENSION`, `STUBS` | `tsx`, and the contract's stubs from `crates/halogen-react/stubs/` | The generators |

- **Choosing one.** `Panel::renderer::<R>()` erases `R` into the crate-private `PanelRenderer` (`PanelRenderer::of::<R>()`), so the panel stays generic over its user alone. The boot check fails, naming the panel, when the panel has no renderer, when `R::SCHEMA` isn't the schema's version, and when the bundle lacks a file of the contract (`app.js`, `app.css`, `fonts.css`, `manifest.json`) or a shared module's entry; each of these joins the single boot report.
- **The crate.** `halogen-react` depends on `halogen` with `default-features = false` and on `laravel-rust`, and ships `src`, `dist` and `stubs`. Its `tests/conforms.rs` runs `halogen::testing::assert_renderer_conforms::<React>()`, which checks the schema version, the bundle's files and its manifest, every shared entry, Halogen's and the renderer's, in both the bundle and the manifest, every stub of the contract, that `STYLESHEET` is a file of `PACKAGE`, and that the ID is a plain name.
- **The fixture renderer.** `halogen`'s own tests boot panels with a renderer over a static bundle in `crates/halogen/tests/support/renderer/`: empty modules for each file of the contract and each shared entry, an `app.css`, a manifest and stubs. It proves that the crate assumes nothing of React, and it is a fixture of the contract, never offered to hosts.

## Panel routes: `routes()`, never `web()`

Under `web()`, the panel's routes would inherit the host's Inertia middleware, whose version check answers 409 on every visit and loops. The panel builds its own stack instead, in this order (`crates/halogen/src/routes.rs`):

```rust
MiddlewareGroup::new()
    .with(compression())                    // tower-http's CompressionLayer through `layer`, without text/csv
    .with(EncryptCookies::except([COOKIE, SCHEME_COOKIE, SIDEBAR_COOKIE])) // cookies the browser writes in plain text
    .with(StartSession)                     // before Inertia, which reads the session
    .with(SetLocale(panel.clone()))         // the locale and the time zone: after the session, which holds the user,
                                            // and before anything that shows a text or a date
    .with(HandleAppearance(panel.branding.theme)) // the first page's theme, from the cookies (D30)
    .with(inertia::middleware(HandleInertiaRequests(panel.clone())))
    .with(PageExpired(panel.clone()))       // wraps `PreventRequestForgery`; inside Inertia, which flashes its toast
    .with(panel.middleware.clone())         // `SendContentSecurityPolicy`, then the host's `Panel::middleware`
```

- The group is applied with `route.prefix(panel.path).middleware(web).with_head(head).group(..)`. Nested groups add `RedirectIfAuthenticated` to the guest pages, and to the panel's pages `Authenticate` with the host's `Panel::auth_middleware`, then `RequireVerifiedEmail`.
- The guest pages are the login and the password reset, each registered by a `fn(&mut Router, &AuthSlugs)` that the panel holds for the page types it was given (`auth/pages.rs`, `AuthRoutes`): `http/handlers/auth.rs`'s `routes::<P: Login>` and `password_resets.rs`'s `routes::<Q, R>`, at the slugs that `Panel::login_route_slug` and its siblings set. A handler generic over the page type, such as `show_login::<P>`, is still a named fn item.
- The saves that validate as the user types, a resource's and a relation manager's `store` and `update`, add `HandlePrecognitiveRequests` (`http/precognition.rs`), which marks a Precognition request and throttles it.
- A live field's `POST {resource}/form-state` (`http/handlers/form_states.rs`) shares that budget through `precognition::throttle()`. It authorizes the request as the page's save, the create or the update of the record, runs the field's `after_state_updated`, and writes nothing.
- A page's header action, on a schema page or a custom page, runs at `POST {panel}/{slug}/actions/{action}` (`http/handlers/page_action_runs.rs`), under the page's policy or `authorize` and the action's own, with its modal, Precognition, rate limit and result.
- Two routes sit outside the stack, behind a throttle alone. `POST {panel}/csp-reports` exists when the policy reports to the panel, with a body limit as well, because browsers send reports without the page's cookies or CSRF token. `GET {panel}/ready` exists with `Panel::readiness_route()`, and answers a deploy's probe with the doctor's checks.
- `route.fallback(..)` inside the panel's group keeps unknown `/admin/*` paths away from the host's fallback.
- Handlers are named fn items, never closures, so that they show in `route:list` and work with `route!()` and `Redirect::intended(handler, ())`. Generic handlers work: `resources::index::<U>`, `assets::show::<R>`.
- A method and a path registered twice fail the application's startup.

## The request's locale and time zone

`SetLocale` resolves the locale (`Panel::locale`, `locale_using`) and the time zone (`Panel::timezone`, `timezone_using`), and stores both in the request's hidden context with `i18n::set_locale` and `i18n::set_timezone` (`laravel::context::add_hidden`).

- Halogen's handlers and builders read them with the crate's `i18n::locale()` and `i18n::timezone()`, and host code reads the zone with the public `halogen::i18n::timezone()`. Never read the machine's zone or the browser's.
- A job that the request dispatches, such as a queued export, inherits the context and so writes in the request's zone. Outside a panel request, as in a console command, the zone is UTC.
- `share` hands both to the renderer as `panel.locale` and `panel.timezone`.

## Inertia from a package

The panel's Inertia middleware is `HandleInertiaRequests` (`crates/halogen/src/http/middleware/handle_inertia_requests.rs`), an `inertia::Middleware`:

- `root_view` renders `halogen::app` with the theme's class, the renderer's `fonts.css`, the page's stylesheet (`Branding::stylesheet`: the renderer's `app.css`, or the host's theme in its place with `Panel::theme`), the branding's nonced `<style>` with the colors and fonts that override the tokens, the asset modules' import map and preloads (`plugin::head`), the shell's first paint for the page's `PageComponent`, and the renderer's `app.js`. A panel without a renderer fails its boot, so the view never renders without one.
- `version` folds together the content hashes of the renderer's `app.js` and `fonts.css` and of the page's stylesheet, `app.css` or the host's theme, with the version of each loaded asset module. `laravel::url::vendor_asset` puts the bundle's hashes in its URLs; the host's theme and a host's asset module are files of the public directory, which Halogen hashes itself and links at `?id=<hash>`. A deploy that changes any of them reloads open pages. Never leave the version `None`, whose default is the host's Vite hash.
- **Pages and props are typed.** Every handler renders through `halogen_schema::PageComponent`, whose variants serialize as `Halogen/Dashboard`, `Halogen/Resources/Index` and the rest, and each page's props are a type of `halogen_schema::props`, which ts-rs exports into `packages/core/src/schema.gen.ts`. A prop built lazily still declares its key and its type there. `halogen::testing` reads every page into its props type with unknown fields denied, so a renamed key fails the demo's tests. A page added to the panel adds its variant and its props type.
- `share` returns `SharedProps`, and runs on every request, partial reloads and polls among them, ahead of both the handler and `Authenticate`:
  - `panel`: the typed `schema::Panel`, as nested props, which carry `locale`, `timezone`, the toasts' and the bell's positions and the asset modules' URLs;
  - `translations`: one `once` prop for each locale and version of the catalog;
  - `auth.user`: the typed `schema::PanelUser`, and never the model as it serializes;
  - the navigation badges and the database notifications, when the panel has them.
- The panel's access rule runs once per request, through `panel_access` (`http/middleware/authenticate.rs`), which `share` asks first and `Authenticate` reuses. Only a user whom the panel admits gets the user's data.
- `configure` encrypts history unless `Panel::without_history_encryption()`, and `auth::logout` calls `inertia::clear_history()`.
- `error_page` returns `Some("Halogen/Error")`, the page that shows an error.

Each visit computes the props that it asks for and no others (D33), so that a partial reload, such as the bell's, runs no other prop's queries:

- **Closures.** Every prop that reads more than the panel and the user is `inertia::lazy`, `optional` or `defer`, in `share` and in the pages' handlers alike. What authorizes the page, such as an edit page's record or the list's `view_any`, still runs in the handler, so a partial reload of a page that the user may not see fails as well.
- **One value for several props.** When props read the same value, as the list's `records`, `can` and `recordUrls` do, they share it through `http::memo::once`. It is built on the framework's `laravel::once_for`, so a request computes the value a single time even when the props resolve together.
- **`once` props.** The browser keeps the sidebar's `panel.navigation` and `panel.userMenu` under `navigation::key`, a hash of the panel's path, the user's attributes, the locale, the catalog's version and the application's run. It keeps a resource's schema under a hash of `resources::visible_schema`, what the user may see without the relationship filters' options, which the list, the create page and the record pages share. Records never go in a `once` prop, since they change between visits: the list sends its relationship filters' options in a `filters` prop of their own, which each full visit reads again and the records' partial reloads leave out.

Call `.without_ssr()` on every `inertia::render`, since SSR belongs to the host. A validation error raised with `?` redirects an Inertia visit back with the error bag, and answers a request that accepts JSON with a 422 `{ message, errors }`.

**Toasts.** Show one with `Notification::send()` (`crates/halogen/src/notification.rs`), then redirect. A request may send several, such as a save's "Created." and its hook's own: `send` keeps the request's toasts in its hidden context (`context::add_hidden`) and flashes them all again as `toasts` with `inertia::flash("toasts", ..)`, so the flash holds every toast in the order sent and the page shows each. `inertia::flash` fails without Inertia's middleware, as in an import's job, where `send` therefore does nothing. Never flash a toast under another key: `schema::Flash` holds `toasts`, `conflict` and the others, and `halogen::testing`'s `assert_notified` reads `toasts`.

## Assets, themes, views and the head

- **`embed!`** reads files at compile time and skips dotfiles. With `APP_DEBUG` on, it reads them from disk while the directory exists, so a watching build needs no Rust rebuild. A missing directory is a compile error, which is one reason why a renderer's `dist/` is committed.
- **The bundle's route.** `vendor_asset(namespace, path)` appends `?id=<hash>`, and the framework's asset route sends a file as `immutable` only at that hash (U27). The bundle's chunks import each other by hashed names without `?id=`, so the panel serves `/vendor/halogen-{id}/{*path}` through a route of its own, `routes::assets::<R>` with `show::<R>` of `http/handlers/assets.rs`, which answers before the framework's: every file of `assets/` is `immutable`, the other files only at their `?id=`, and all of them are compressed. The namespace `halogen-{id}` stays registered with `routing().assets()` for `vendor_asset`. With `APP_DEBUG` on, the route reads a file from `R::DIST` while the directory exists, as `embed!` does, since an `Embedded`'s directory is crate-private. It requires a plain path, and a host's file at `public/vendor/halogen-react/*` doesn't replace the embedded one.
- **Host themes.** `Panel::theme` takes a path of the public directory (`branding.rs`, `HostTheme`). The builder refuses a URL that isn't one, the boot refuses a file that isn't there, and the hash is read once, or on every request in debug mode, so that a rebuilt theme reloads open pages during development too.
- **Asset modules** are typed by their target (`plugin.rs`). `AssetModule::new::<T>(url)` is a file of the public directory, hashed as the theme is, and `AssetModule::embedded::<T>(namespace, files, path)` a plugin's embedded files, registered at `/vendor/{namespace}/*`; `T` is a renderer or `halogen::CustomElements` (`custom_elements.rs`). `.components([..])` and `.pages([..])` list what a module registers. The panel loads its renderer's modules and every custom-element module, and leaves out a plugin's module for another renderer, since a plugin may ship one for each renderer it supports; a host's module for another renderer fails the boot. An embedded namespace may be neither `halogen` nor any `halogen-{id}`.
- **The import map.** `plugin::head` writes the import map, which has to come before every module script, and a `modulepreload` for each loaded module. Halogen owns the neutral half, `SHARED_MODULES` in `plugin.rs`: `@halogenhq/core`, `@halogenhq/core/registry` and `@inertiajs/core`, at `runtime/halogen-core.js`, `runtime/halogen-core-registry.js` and `runtime/inertia-core.js`, which every renderer's bundle provides. The renderer adds its own `SHARED_MODULES`. Each specifier resolves to its entry's URL in the renderer's namespace, so a host's module shares the panel's core, registry, Inertia router and framework. Each module's relative imports map to their content hashes, which join the Inertia version.
- **Tower layers** become middleware through `laravel::http::layer`, as `compression()` (`http/middleware/mod.rs`) wraps tower-http's `CompressionLayer`. Its predicate leaves out `text/csv`, so that a streamed export goes out as it is produced.
- **The head.** `RouteGroup::with_head` sets `Head::new().exact_title(brand).title_template("%s · Brand").robots([Robots::NoIndex, Robots::NoFollow])` on the panel's group.

## Requests, validation and auth

- **Bodies.** `Json<T>` needs `#[laravel::input]` on `T`, and `Json<Map<String, Value>>` takes input whose shape is known only at runtime. To read a typed body and the `Request` both, call `request.load_input().await?`, then `request.parse::<T>()`. Parse a struct with `Password` fields first, so that the passwords are scrubbed from the old input flashed back on an error.
- **Query strings.** `Query<T>` needs a `#[laravel::query]` struct, and `request.uri().query()` gives the raw string for a query whose shape is known only at runtime, such as a table's.
- **Runtime validation.** `Rules::new().field(name, [Rule::…]).validate(&map).await?`, with `.sometimes(name)` for a partial update, and `InvalidInput::new().with(field, message)` for an error of your own.
- **`laravel::db::Value::from(x)`** hits E0275. Write `let value: Value<'static> = x.into();`, or pass `x` directly.
- **The login pages are types** (`crates/halogen/src/auth/pages.rs`): `Login`, `RequestPasswordReset` and `ResetPassword`, each with a `Data: Input`, a `form` built from the panel's fields (`LoginFields` and its siblings) and an `authenticate` that checks the request first. The panel's own are `PanelLogin<U>` and its siblings; `Panel::login::<P>()` and `password_reset_pages::<Q, R>()` take the host's. A handler validates the page's form with `auth::validate`, as a create, which refuses a `unique` field, since a guest's form has no table.
- **Login** (`http/handlers/auth.rs`). `auth.validate(login, &password)` returns `Option<U>`, with the field's name from `U::LOGIN_FIELD`. Check the panel's access, then `auth.login(&user).remember(remember)`. Throttle with `rate_limit::check`, `hit` and `clear` against a `Limit`. An attempt over a limit is `throttled(..)`'s `InvalidInput` on the login field, whose message `trans_choice("auth.throttled", seconds)` takes from `TooManyAttempts::retry_after()`, so the page keeps its form; the reset pages share it.
- **Password reset** (`http/handlers/password_resets.rs`). `Passwords::send_reset_link_with` forgets the token and returns the send's error when the mail fails to queue. Hand that error to `laravel::report` and answer as for a link sent, so that the reply never tells who has an account.
- **Policies are function items** that implement `laravel::auth::Ability`, sync or async. The resource macro calls them directly, and the panel's access rule is erased into the crate-private `BoxAbility`. Call `.check(Some(user), record).await?`, then `.authorize()?`, a 403 with the policy's message, or `.allowed()`.
- **Guests.** On a JSON route, or in an application without a login page, Halogen rejects a guest by handing the request to `laravel::auth::Authenticate.handle(request, next)`.

## Config, commands, generators and migrations

- **Config.** A config section is a struct that derives `laravel::config::Section`, whose fields carry `#[env("…", default = …)]`, and `config.discover(env!("CARGO_CRATE_NAME"), env)` loads it. A plugin's `Config` is such a section (`crates/halogen/docs/plugins.md`).
- **Commands** are `#[laravel::console::command("make:halogen-resource")]` functions, which `app.discover(env!("CARGO_CRATE_NAME"))` finds. `halogen:doctor` and `halogen:prune` need the panel. `halogen:install`, `halogen:stubs` and the `make:halogen-*` generators sit behind the `generators` feature, and a generator that writes frontend code takes `Inject<PanelRenderer>`: the panel's renderer, or the `R` of `HalogenServiceProvider::<R>`. No generator takes a framework flag; `--element` chooses the framework-free kind.
- **Templates.** laravel-rust has no stub API, so the generators keep their templates as `*.stub` files with `{{ key }}` values that they fill in (`console/stubs.rs`). Halogen's own live in `crates/halogen/src/console/stubs/`: the Rust stubs, and the custom elements' `element.{field,column,entry,widget,hook,page}.js.stub`, which name no framework. A renderer's are its `STUBS`, by the contract's names (`component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config`, `theme.css`), in `crates/halogen-react/stubs/` for React. A generator prefers the application's copy in `stubs/halogen/`, which `halogen:stubs` writes for both kinds, a component's and a page's in the renderer's `EXTENSION`.
- **What the generators write.**
  - `make:halogen-component` writes `resources/js/halogen/components/{kebab}.{ext}` and its loader's line in `resources/js/halogen-extensions.ts`. When it creates that module, it prints the Vite config that builds it, from the renderer's stub, with every specifier of the import map, Halogen's and the renderer's, filled in as external so that they can't drift. With `--element`, it writes a custom element and registers it in `public/halogen/elements.js`.
  - `make:halogen-page Name --custom` writes a `CustomPage` and its component, and `make:halogen-plugin` the plugin's embedded module for the renderer, or with `--element` as custom elements.
  - `make:halogen-theme` writes `@import '{STYLESHEET}'` and prints the install line of `PACKAGE`.
  - `halogen:install` writes `.renderer::<{PATH}>()` into the panel, which its `panel_boots` test boots.
- **Writing files.** Generators write through `console/project.rs` with `std::fs`, never over an existing file without `--force`, and format the Rust they generate with rustfmt and the application's `rustfmt.toml`.
- **Registering what was written.** To register its output, a generator edits the host's source through `console/edit.rs`, as `make:halogen-theme` adds `.theme("/build/halogen/theme.css")` to the panel. A file that isn't laid out as the generator expects gets no guess: the generator prints the line to add instead.
- **The bundled agent skill.** `crates/halogen/resources/agents/halogen/SKILL.md` ships in the crate, and `halogen:install --agents` writes it to the host's `.agents/skills/halogen/`, without the hidden lines of its Rust samples, along with the `scripts/docs-path.sh` that finds the installed Halogen's docs. Its samples compile as doctests in the demo (`cargo test -p halogen-demo --doc`).
- **Migrations.** `laravel::db::migrations!` needs the `database` feature, so `halogen` registers none. A table that the panel needs is written into the host as a migration of its own, as `halogen:install --notifications` does for the notifications table.
