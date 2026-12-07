---
name: writing-laravel-rust-packages
description: Writes Laravel for Rust package code for the halogen crates — the panel's ServiceProvider and HalogenServiceProvider, the Registrar, the Renderer trait and the renderer crate (halogen-react) whose embedded bundle the panel serves, panel route groups and middleware stacks, clusters' prefixes and the resources' routes under them, the guest pages (login and password reset) as typed pages with their routes and throttles, the request's locale and time zone, Inertia from a package with typed pages and props, toasts flashed per request, embedded views and assets, the import map, host themes and asset modules typed by target, container services, config sections, console commands, generators that write from Halogen's and the renderer's stubs, and published migrations — with APIs verified against laravel-rust 0.2.x. Use when editing crates/halogen (panel.rs, renderer.rs, routes.rs, cluster.rs, plugin.rs, branding.rs, auth/**, notification.rs, http/**, console/**) or crates/halogen-react, adding a package-level feature, or when a framework API behaves unexpectedly.
---

# Writing Laravel for Rust packages (Halogen)

Halogen is a Laravel for Rust package. The `halogen` crate registers a panel into a host application through a service provider, and a renderer crate, `halogen-react` in v1, embeds the bundle that draws the panel. This skill covers that package side: providers, renderers, routes and middleware, Inertia, assets, requests and auth, commands and generators.

Start from the framework's own docs, `packages.md`, `routing.md`, `middleware.md`, `inertia.md` and `container.md`, in the directory that `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` prints. Where they are silent, read the source and the rustdoc under `~/.cargo/registry/src/index.crates.io-*/laravel-rust*-<version>/`, and cite the `file:line` you rely on.

## Rules for package code

`AGENTS.md` (Rules) bans framework internals, keeps the `halogen` crate free of any database driver, keeps `laravel-rust` a caret requirement, and keeps every UI framework out of `halogen`. In package code, those become four rules:

- **No internals.** Never use a `#[doc(hidden)]` or `__`-prefixed item, such as `Embedded::__new`, `CreateBuilder`, `Builder::__query` or `laravel::auth::unauthenticated`, nor anything private to the framework's crates, such as the `INTENDED` constant or an `Embedded`'s directory. Halogen writes the `"url.intended"` session key itself, and takes a renderer's directory from `Renderer::DIST` (upstream ask U47).
- **No driver.** The `database` feature compiles only with `database-postgres`, `database-mysql` or `database-sqlite`, so database code lives in what `#[halogen::resource]` and the other macros generate in the host crate. Rules that need the database are generated there as well, such as `Rule::unique(Post::slug).ignore(post.id)` through `laravel::validation::DatabaseRules`, and so is `halogen:doctor`'s inspection of a table through `schema()`.
- **No framework.** `halogen` reaches a renderer only through the `Renderer` trait. Its code, comments, stubs and tests name no UI framework, and `cargo tree -p halogen -e normal` lists no `halogen-react`; the root `npm run check` greps for the words (`halogen-frontend`).
- **The dependency is named `laravel`.** `laravel::embed!` expands to `::laravel::…`, so any other name breaks the macro.

## The providers

The panel itself, `Panel<U>`, is the service provider, and its `register` (`crates/halogen/src/panel.rs`) goes like this:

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

- **Adding the panel.** A host adds it with `.with_providers(|providers| { providers.add(panel()); })`. The application's own callbacks run after the providers', so the application can override whatever a provider registers.
- **What the builder holds.** `Panel::resource::<R>()` is `configured_resource(R::default())`, and `configured_resource(resource)` takes a resource value, so one resource type may stand in the panel several times under configurations of its own, each with its slug. A resource or a schema page that joins a cluster adds the cluster's page, `cluster.rs`'s `RegisteredCluster`, the first time a member brings it (`join_cluster`), so a cluster needs no registration of its own.
- **Booting.** `boot(&self, &Container)` may return an error, which stops the startup. The panel's boot check (`boot.rs`, `check_with`) runs there, against the final configuration, and reports every problem in one report: what the builders noted, the renderer, the slugs, the login pages' and the clusters' among them, resources that relationships miss, the messages of the locale and of the catalogs, each plugin's components against its modules, and the files that only the configuration locates, such as a files disk that isn't private, or a theme or an asset module missing from the public directory.
- **Commands before a panel.** `HalogenServiceProvider::<R>::new()` registers only the commands, with `R` as their `PanelRenderer`, so that an application can run `halogen:install` and the generators before it has a panel. The installer must know the renderer before any panel exists, which is why the provider carries it rather than a `--renderer` flag. Once the panel is registered, it registers the same commands with its own renderer.
- **Auth configuration.** A package can't register auth guards or mark auth pages, because the `Registrar`'s auth configuration is private to the framework. Halogen uses the host's session guard through `Auth<U>`, `Authenticated<U>` and `request.user::<U>()`. The session and the guard are global, so a login to the panel is a login to the host as well.

## Renderers

A renderer has two halves: an npm package that builds a bundle, and a Rust crate that embeds the bundle and implements `halogen::Renderer` (`crates/halogen/src/renderer.rs`). v1 ships one, `halogen-react` (`crates/halogen-react/src/lib.rs`), whose `React` declares:

| Item | `React`'s value | Who reads it |
|---|---|---|
| `ID` | `react` | Boot errors, the target of asset modules, the namespace `halogen-react` |
| `PATH` | `halogen_react::React` | `halogen:install`, which writes `.renderer::<halogen_react::React>()` into the panel |
| `PACKAGE`, `STYLESHEET` | `@halogenhq/react` and its `@halogenhq/react/app.css` | `make:halogen-theme`, which prints the install line of the one and imports the other |
| `SCHEMA` | `halogen::schema::VERSION`, as the crate compiled it | The boot check |
| `ASSETS`, `DIST` | `laravel::embed!("dist")`, `concat!(env!("CARGO_MANIFEST_DIR"), "/dist")` | The bundle's route |
| `SHARED_MODULES` | `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react` and `@halogenhq/react`, each to its `runtime/*.js` entry | The import map |
| `EXTENSION`, `STUBS` | `tsx`, and the contract's stubs from `crates/halogen-react/stubs/` | The generators |

- **Choosing a renderer.** `Panel::renderer::<R>()` erases `R` into the crate-private `PanelRenderer` (`PanelRenderer::of::<R>()`), which keeps the panel generic over its user alone. The boot check fails, naming the panel, when the panel has no renderer, when `R::SCHEMA` differs from the schema's version, and when the bundle lacks a file of the contract (`app.js`, `app.css`, `fonts.css`, `manifest.json`) or a shared module's entry; each of these goes into the single boot report.
- **The crate.** `halogen-react` depends on `halogen` with `default-features = false` and on `laravel-rust`, and ships `src`, `dist` and `stubs`. Its `tests/conforms.rs` runs `halogen::testing::assert_renderer_conforms::<React>()`, which checks the schema version; the bundle's files and its manifest; every shared entry, Halogen's and the renderer's, in both the bundle and the manifest; every stub of the contract; that `STYLESHEET` is a file of `PACKAGE`; and that the ID is a plain name.
- **The fixture renderer.** `halogen`'s own tests boot panels with a renderer over a static bundle in `crates/halogen/tests/support/renderer/`: empty modules for each file of the contract and each shared entry, an `app.css`, a manifest and stubs. It proves that the crate assumes nothing of React. It is a fixture of the contract, and never offered to hosts.

## Panel routes: `routes()`, never `web()`

Under `web()`, the panel's routes would inherit the host's Inertia middleware, whose version check answers every visit with a 409 and loops. The panel builds its own stack instead, in this order (`crates/halogen/src/routes.rs`):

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

The group is applied with `route.prefix(panel.path).middleware(web).with_head(head).group(..)`. Inside it:

- **Nested groups.** The guest pages get `RedirectIfAuthenticated`. The panel's pages get `Authenticate` with the host's `Panel::auth_middleware`, then `RequireVerifiedEmail`.
- **The guest pages** are the login and the password reset, registered for the page types that the panel was given (see [The guest pages](#the-guest-pages)), at the slugs that `Panel::login_route_slug` and its siblings set.
- **Pages before resources.** Each page registers its own fixed paths (`AnyPage::routes`), ahead of the resources' `/{resource}`, whose slugs the boot check keeps apart from the pages'. A cluster's page is one of them: `GET {panel}/{cluster}` (`cluster::show`) redirects to the first member that the user may open, or answers `403`.
- **The resources** answer at `/{resource}` and below (`resource_routes`), which `Panel::find` resolves by slug. A simple resource keeps its create and edit routes, whose handlers answer `404`, since its list's modal creates and edits under `?create=1` and `?edit={key}`, and its store and update go `Redirect::back()` to that list.
- **Clusters' prefixes.** The resource routes register once more under each cluster's prefix, `{panel}/{cluster}/{resource}`, with `InCluster(slug)` (`cluster.rs`), which keeps the cluster in the request's hidden context. `Panel::find` reads it back (`cluster::current`) and looks the slug up as `{cluster}/{slug}`, so a resource of a cluster answers under its prefix alone and any other resource outside every prefix. A cluster's member resource has the whole path as its `slug()`, which every URL that the panel builds of it, its schema's slug and the testing helpers follow; a member page's path comes from `PanelPage::CLUSTER`.
- **Precognition.** The saves that validate as the user types, a resource's and a relation manager's `store` and `update`, add `HandlePrecognitiveRequests` (`http/precognition.rs`), which marks a Precognition request and throttles it.
- **Live fields.** A live field's `POST {resource}/form-state` (`http/handlers/form_states.rs`) shares that throttle's budget through `precognition::throttle()`. It authorizes the request as the page's save would, the create or the record's update, runs the field's `after_state_updated`, and writes nothing.
- **Page actions.** A header action on a schema page or a custom page runs at `POST {panel}/{slug}/actions/{action}` (`http/handlers/page_action_runs.rs`), under the page's policy or `authorize` and the action's own, with its modal, Precognition, rate limit and result.
- **The fallback.** `route.fallback(..)` inside the panel's group keeps unknown `/admin/*` paths away from the host's fallback.

Two routes sit outside the stack, behind a throttle alone. `POST {panel}/csp-reports` exists when the policy reports to the panel, and also has a body limit, because browsers send reports without the page's cookies or CSRF token. `GET {panel}/ready` exists with `Panel::readiness_route()`, and answers a deploy's probe with the doctor's checks.

Handlers are named fn items, never closures, so they show in `route:list` and work with `route!()` and `Redirect::intended(handler, ())`. Generic handlers work too, as `resources::index::<U>`, `assets::show::<R>` and `show_login::<P>` do. Registering the same method and path twice fails the application's startup.

## The request's locale and time zone

`SetLocale` resolves the locale (`Panel::locale`, `locale_using`) and the time zone (`Panel::timezone`, `timezone_using`), and keeps both in the request's hidden context through `i18n::set_locale` and `i18n::set_timezone` (`laravel::context::add_hidden`).

- **Reading them.** Halogen's handlers and builders read them with the crate's `i18n::locale()` and `i18n::timezone()`, and host code reads the zone with the public `halogen::i18n::timezone()`. Never read the machine's zone or the browser's.
- **Outside the request.** A job that the request dispatches, such as a queued export, inherits the context, so it writes in the request's zone. Outside any panel request, as in a console command, the zone is UTC.
- **The renderer** receives both from `share`, as `panel.locale` and `panel.timezone`.

## Inertia from a package

### The middleware

`HandleInertiaRequests` (`crates/halogen/src/http/middleware/handle_inertia_requests.rs`) is the panel's own `inertia::Middleware`:

- **`root_view`** renders `halogen::app` with the theme's class, the renderer's `fonts.css`, the page's stylesheet (`Branding::stylesheet`: the renderer's `app.css`, or in its place the host's theme from `Panel::theme`), the branding's nonced `<style>` with the colors and fonts that override the tokens, the asset modules' import map and preloads (`plugin::head`), the shell's first paint for the page's `PageComponent`, and the renderer's `app.js`. A panel without a renderer fails its boot, so the view never renders without one.
- **`version`** folds together the content hashes of the renderer's `app.js` and `fonts.css`, of the page's stylesheet, `app.css` or the host's theme, and the version of each loaded asset module. `laravel::url::vendor_asset` puts the bundle's hashes in its URLs, while the host's theme and a host's asset module are files of the public directory, which Halogen hashes itself and links at `?id=<hash>`. A deploy that changes any of them reloads open pages. Never leave the version `None`, whose default is the host's Vite hash.
- **`share`** returns `SharedProps`, and runs on every request, partial reloads and polls included, ahead of both the handler and `Authenticate`:
  - `panel`: the typed `schema::Panel`, as nested props, which carry `locale`, `timezone`, the positions of the toasts, of the bell and of the sub-navigation, and the asset modules' URLs;
  - `translations`: a `once` prop per locale and catalog version;
  - `auth.user`: the typed `schema::PanelUser`, never the model as it serializes;
  - the navigation badges and the database notifications, for a panel that has them.
- **The panel's access rule** runs once per request, through `panel_access` (`http/middleware/authenticate.rs`), which `share` asks first and `Authenticate` reuses. Only a user whom the panel admits receives the user's data.
- **`configure`** encrypts history unless `Panel::without_history_encryption()`, and `auth::logout` calls `inertia::clear_history()`.
- **`error_page`** returns `Some("Halogen/Error")`, the page that shows an error.

### Typed pages and props

Every handler renders through `halogen_schema::PageComponent`, whose variants serialize as `Halogen/Dashboard`, `Halogen/Resources/Index` and so on, and each page's props are a type of `halogen_schema::props`, which ts-rs exports into `packages/core/src/schema.gen.ts`. A prop built lazily still declares its key and its type there. `halogen::testing` reads every page into its props type with unknown fields denied, so a renamed key fails the demo's tests. A page added to the panel brings its variant and its props type.

- **Headings.** A resource's pages carry a `heading` prop, a `schema::PageHeading` of the title, heading, subheading and last breadcrumb that `Resource::page_heading` words for the user, each part left out where the page keeps its default. A record's title travels with the record under `schema::RECORD_TITLE`, `$title`, from `Resource::record_title`.
- **Sub-navigation.** The pages of a record, and the members of a cluster, carry their `subNavigation` items, each with its absolute URL from `panel.url`, and a cluster's member pages start their breadcrumbs with `ClusterInfo::breadcrumb`.

Call `.without_ssr()` on every `inertia::render`, since SSR belongs to the host. A validation error raised with `?` sends an Inertia visit back with the error bag, and answers a request that accepts JSON with a 422 `{ message, errors }`.

### Props computed on demand

A visit computes the props it asks for and no others (D33), so that a partial reload, such as the bell's, runs no other prop's queries:

- **Closures.** Every prop that reads more than the panel and the user is `inertia::lazy`, `optional` or `defer`, in `share` and in the pages' handlers alike. What authorizes the page, such as an edit page's record or the list's `view_any`, still runs in the handler, so a partial reload of a page that the user may not see fails too.
- **A prop that the URL asks for.** A simple resource's list sends its `recordModal`, what the create or edit modal starts from, as `inertia::lazy` when the URL opens the modal (`?create=1` or `?edit={key}`), so a reload or a shared link draws it with the list, and as `inertia::optional` otherwise, so the list's own visits never compute it and the modal asks for it alone as it opens (`record_modal_prop` in `http/handlers/resources.rs`).
- **One value for several props.** Props that read the same value, as the list's `records`, `can` and `recordUrls` do, share it through `http::memo::once`. It is built on the framework's `laravel::once_for`, so a request computes the value a single time even when the props resolve together.
- **`once` props.** The browser keeps the sidebar's `panel.navigation` and `panel.userMenu` under `navigation::key`, a hash of the panel's path, the user's attributes, the locale, the catalog's version and the application's run. It keeps a resource's schema under a hash of `resources::visible_schema`, what the user may see without the relationship filters' options, which the list, the create page and the record pages share. Records never go in a `once` prop, because they change between visits: the list sends its relationship filters' options in a `filters` prop of their own, which each full visit reads again and the records' partial reloads leave out.

### Toasts

A handler shows a toast with `Notification::send()` (`crates/halogen/src/notification.rs`), then redirects. A request may send several, such as a save's "Created." beside its hook's own. `send` keeps the request's toasts in its hidden context (`context::add_hidden`) and flashes all of them again under `toasts` with `inertia::flash("toasts", ..)`, so the flash holds every toast in the order sent and the page shows each one. `inertia::flash` fails without Inertia's middleware, as in an import's job, so there `send` does nothing. Never flash a toast under another key: `schema::Flash` holds `toasts`, `conflict` and the others, and `halogen::testing`'s `assert_notified` reads `toasts`. A save from a simple resource's modal that another save overtook flashes `conflict` and goes back to the list, whose modal asks which values to keep.

## Assets, themes, views and the head

- **`embed!`** reads files at compile time and skips dotfiles. With `APP_DEBUG` on, it reads them from disk for as long as the directory exists, so a watching build needs no Rust rebuild. A missing directory is a compile error, which is one reason why a renderer's `dist/` is committed.
- **The bundle's route.** The framework's asset route marks a file `immutable` only at the `?id=<hash>` that `vendor_asset(namespace, path)` appends (U27), but the bundle's chunks import each other by hashed names without `?id=`. The panel therefore serves `/vendor/halogen-{id}/{*path}` itself, ahead of the framework, through `routes::assets::<R>` and `http/handlers/assets.rs`'s `show::<R>`: everything under `assets/` is `immutable`, any other file only at its `?id=`, and every response is compressed. `routing().assets()` keeps the namespace `halogen-{id}` registered for `vendor_asset`. With `APP_DEBUG` on, the route reads from `R::DIST` while that directory exists, as `embed!` would, because an `Embedded`'s directory is private to the framework. Only plain paths are served, and a host's file at `public/vendor/halogen-react/*` can't shadow the embedded one.
- **Host themes.** `Panel::theme` takes a path of the public directory (`branding.rs`, `HostTheme`). The builder refuses a URL that isn't one, the boot refuses a file that isn't there, and the hash is read once, or on every request in debug mode, so that a rebuilt theme reloads open pages during development as well.
- **Asset modules** are typed by their target (`plugin.rs`). `AssetModule::new::<T>(url)` is a file of the public directory, hashed as the theme is, and `AssetModule::embedded::<T>(namespace, files, path)` a plugin's embedded files, registered at `/vendor/{namespace}/*`. `T` is a renderer or `halogen::CustomElements` (`custom_elements.rs`), and `.components([..])` and `.pages([..])` list what a module registers. The panel loads its renderer's modules and every custom-element module, and leaves out a plugin's module for another renderer, since a plugin may ship one for each renderer it supports; a host's module for another renderer fails the boot. An embedded namespace may be neither `halogen` nor any `halogen-{id}`.
- **The import map.** `plugin::head` writes the import map, which must precede every module script, and one `modulepreload` per loaded module. The neutral half of the map is Halogen's, `SHARED_MODULES` in `plugin.rs`: `@halogenhq/core`, `@halogenhq/core/registry` and `@inertiajs/core`, mapped to `runtime/halogen-core.js`, `runtime/halogen-core-registry.js` and `runtime/inertia-core.js`, which every renderer's bundle has to provide. The renderer contributes its own `SHARED_MODULES` on top. Every specifier points at its entry's URL in the renderer's namespace, which is how a host's module comes to share the panel's core, registry, Inertia router and framework. A module's relative imports map to their content hashes, and those hashes join the Inertia version.
- **Tower layers** turn into middleware with `laravel::http::layer`, which is how `compression()` (`http/middleware/mod.rs`) wraps tower-http's `CompressionLayer`. Its predicate skips `text/csv`, so a streamed export leaves as fast as it is produced.
- **The head.** The panel's group gets `Head::new().exact_title(brand).title_template("%s · Brand").robots([Robots::NoIndex, Robots::NoFollow])` through `RouteGroup::with_head`.

## Requests and validation

- **Bodies.** `Json<T>` needs `#[laravel::input]` on `T`, and `Json<Map<String, Value>>` takes input whose shape is known only at runtime. To read both a typed body and the `Request`, call `request.load_input().await?`, then `request.parse::<T>()`. Parse a struct with `Password` fields first, so that the passwords are scrubbed from the old input that an error flashes back.
- **Query strings.** `Query<T>` needs a `#[laravel::query]` struct, and `request.uri().query()` gives the raw string of a query whose shape is known only at runtime, such as a table's or the list modal's `create` and `edit`, which `form_urlencoded::parse` reads.
- **Runtime validation.** Validate a map with `Rules::new().field(name, [Rule::…]).validate(&map).await?`, adding `.sometimes(name)` for a partial update; raise an error of your own with `InvalidInput::new().with(field, message)`.
- **`laravel::db::Value::from(x)`** fails with E0275. Write `let value: Value<'static> = x.into();` instead, or pass `x` as it is.
- **Policies are function items** implementing `laravel::auth::Ability`, either sync or async. The resource macro calls them as they are, while the panel's access rule is erased into the crate-private `BoxAbility`. A check is `.check(Some(user), record).await?`, followed by `.authorize()?`, which is a 403 carrying the policy's message, or by `.allowed()`.
- **Guests.** Where there is no login page to redirect to, on a JSON route or in an application without one, Halogen refuses a guest by passing the request to `laravel::auth::Authenticate.handle(request, next)`.
- **Request context.** State that a middleware hands the handlers, such as the cluster of the route's prefix or a nested resource's parent record, goes in the request's hidden context (`laravel::context::add_hidden`), which a job that the request dispatches inherits and no response shows.

## The guest pages

The login and the password reset are typed pages (`crates/halogen/src/auth/pages.rs`):

- **The page types.** `Login`, `RequestPasswordReset` and `ResetPassword` each have a `Data: Input`, a `form` built from the panel's fields (`LoginFields` and its siblings), and an `authenticate` that checks the request first. The panel's own pages are `PanelLogin<U>` and its siblings, and `Panel::login::<P>()` and `password_reset_pages::<Q, R>()` take the host's.
- **Their routes.** Each kind registers through a `fn(&mut Router, &AuthSlugs)` that the panel holds for the page types it was given (`AuthRoutes`): `http/handlers/auth.rs`'s `routes::<P: Login>` and `password_resets.rs`'s `routes::<Q, R>`. A handler generic over the page type, such as `show_login::<P>`, is still a named fn item.
- **Validation.** A handler validates the page's form with `auth::validate`, as a create does, which refuses a `unique` field, since a guest's form has no table.
- **The login** (`http/handlers/auth.rs`). `auth.validate(login, &password)` returns `Option<U>`, with the field's name from `U::LOGIN_FIELD`. Check the panel's access, then call `auth.login(&user).remember(remember)`.
- **Throttling.** The login throttles with `rate_limit::check`, `hit` and `clear` against a `Limit`. An attempt over the limit is `throttled(..)`'s `InvalidInput` on the login field, whose message `trans_choice("auth.throttled", seconds)` takes from `TooManyAttempts::retry_after()`, so the page keeps its form. The reset pages throttle the same way.
- **The password reset** (`http/handlers/password_resets.rs`). `Passwords::send_reset_link_with` forgets the token and returns the send's error when the mail fails to queue. Hand that error to `laravel::report` and answer as for a link sent, so that the reply never tells who has an account.

## Config, commands, generators and migrations

- **Config.** A section of config is a struct deriving `laravel::config::Section`, with `#[env("…", default = …)]` on its fields, which `config.discover(env!("CARGO_CRATE_NAME"), env)` loads. A plugin's `Config` is one (`crates/halogen/docs/plugins.md`).
- **Commands** are functions marked `#[laravel::console::command("make:halogen-resource")]`, found by `app.discover(env!("CARGO_CRATE_NAME"))`. `halogen:doctor` and `halogen:prune` need a panel. The `generators` feature gates `halogen:install`, `halogen:stubs` and the `make:halogen-*` generators, and a generator that writes frontend code injects `Inject<PanelRenderer>`, which is the panel's renderer or else the `R` of `HalogenServiceProvider::<R>`. Generators take no framework flag; `--element` is how one asks for the framework-free kind.
- **Templates.** laravel-rust has no stub API, so the generators keep their templates as `*.stub` files with `{{ key }}` values that they fill in (`console/stubs.rs`). Halogen's own live in `crates/halogen/src/console/stubs/`: the Rust stubs, `cluster.rs.stub` among them, and the custom elements' `element.{field,column,entry,widget,hook,page}.js.stub`, which name no framework. A renderer's are its `STUBS`, under the contract's names (`component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config`, `theme.css`), in `crates/halogen-react/stubs/` for React. A generator prefers the application's copy in `stubs/halogen/`, which `halogen:stubs` writes for both kinds, a component's and a page's in the renderer's `EXTENSION`.
- **The generators' output.**
  - `make:halogen-resource Post` writes the resource, a policy when the model has none, and the panel's `.resource::<..>()`; `--simple` adds `simple` to the macro's arguments, for a list that creates and edits in its modal.
  - `make:halogen-cluster Website` writes `WebsiteCluster` into `src/admin/clusters/website.rs` and declares the module in `src/admin/clusters/mod.rs` and `src/admin/mod.rs`. A cluster needs no registration, so the command prints the `cluster = WebsiteCluster` argument of a resource and of a page instead of editing the panel.
  - `make:halogen-component` writes `resources/js/halogen/components/{kebab}.{ext}` and its loader's line in `resources/js/halogen-extensions.ts`. When it creates that module, it also creates the pipeline that builds and loads it: `vite.halogen.config.ts` from the renderer's `extensions.vite.config` stub, with every specifier of the import map, Halogen's and the renderer's, filled in as external, so that the two can't drift apart; the `build:halogen` and `watch:halogen` scripts in `package.json`, edited through `serde_json` with its keys' order and indentation kept; and the panel's `.asset_module(..)` call. It prints `npm install --save-dev` with the renderer's `PACKAGE` and the packages that the config imports, and lets npm pick their versions. With `--element`, it writes a custom element, registers it in `public/halogen/elements.js`, and adds that module to the panel.
  - `make:halogen-page Name` writes a schema page and its test, `--form` one with a data struct, a field, `mount`, `submit` and a test that saves it, and `--read-only` one with an entry and `mount`. `--custom` writes a `CustomPage` and its component, with the same pipeline as `make:halogen-component`, and `make:halogen-plugin` writes the plugin's embedded module for the renderer, or, with `--element`, as custom elements.
  - `make:halogen-theme` writes `@import '{STYLESHEET}'` and prints the line that installs `PACKAGE`.
  - `halogen:install` writes `.renderer::<{PATH}>()` into the panel, and its `panel_boots` test boots the result.
- **Writing files.** A generator writes with `std::fs` through `console/project.rs`, overwrites an existing file only with `--force`, and runs rustfmt with the application's `rustfmt.toml` over the Rust it writes.
- **Registering what was written.** A generator registers its output by editing the host's source through `console/edit.rs`, as `make:halogen-theme` adds `.theme("/build/halogen/theme.css")` to the panel. A file that isn't laid out as the generator expects gets no guess: the generator prints the line to add instead.
- **The bundled agent skill.** `crates/halogen/resources/agents/halogen/SKILL.md` ships in the crate, and `halogen:install --agents` writes it into the host's `.agents/skills/halogen/`, without the hidden lines of its Rust samples, together with the `scripts/docs-path.sh` that finds the installed Halogen's docs. Its samples compile as doctests in the demo (`cargo test -p halogen-demo --doc`).
- **Migrations.** `laravel::db::migrations!` needs the `database` feature, so `halogen` registers none. A table that the panel needs goes into the host as a migration of its own, as `halogen:install --notifications` writes the notifications table's.
