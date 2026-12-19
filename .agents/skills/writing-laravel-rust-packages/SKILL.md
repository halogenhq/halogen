---
name: writing-laravel-rust-packages
description: Writes Laravel for Rust package code for Halogen's crates, on laravel-rust 0.4.x. Covers the panel as a ServiceProvider (register, boot checks, panels as types, plugins), the Renderer trait and the halogen-react crate, the panel's own middleware stack and routes, the MCP, API and probe routes outside it, the toolbox that programs act through, the assistant with its runs, stream and conversations, its screens, tenants and billing, the request's hidden context and queued work's Workplace, Inertia from a package (root view, shared props, typed pages, once and lazy props, toasts), what a request answers once (a resource's schema and its key, the policy's answers about a record), request validation, the guest pages, embedded assets, themes and asset modules, Cargo features, console commands, generators and their stubs. Use when editing rust/halogen outside its form, table, entry and widget builders, when editing rust/halogen-react, when adding a package-level feature such as a route, a middleware, a command or a shared prop, or when a framework API behaves unexpectedly.
---

# Building Halogen's packages on Laravel for Rust

A host registers a service provider for each panel. The provider binds the panel, checks it with its plugins and resources, and mounts its routes and assets. A renderer crate such as `halogen-react` embeds the bundle that draws it.

The crates live in the Cargo workspace `rust/`: `halogen`, `halogen-macros`, `halogen-schema` and `halogen-react`. A bare path below, such as `panel/provider.rs`, is relative to `rust/halogen/src/`.

| Area | Where |
|---|---|
| Tenants, tenant domains, billing | [references/tenants.md](references/tenants.md) |
| The bundle's route, themes, asset modules, the import map | [references/assets.md](references/assets.md) |
| Config, Cargo features, commands, generators, stubs, migrations | [references/console.md](references/console.md) |
| A resource, field, column, action or page from its builder to its docs | `halogen-components` |
| The npm packages, the bundle's build and CI's copies | `halogen-frontend` |
| Tests, fixtures and the commands that reproduce a CI job | `testing-halogen` |
| The Go edition's package side | `writing-halogen-go-packages` |

Read the framework's guides before its source: `packages.md`, `routing.md`, `middleware.md`, `requests.md`, `inertia.md`, `events.md`, `context.md`, `queues.md` and `container.md`. The `docs-path.mjs` script of the `writing-laravel-rust-apps` skill, run in `rust/`, prints their directory. Where they are silent, read the source under `~/.cargo/registry/src/index.crates.io-*/laravel-rust*-<version>/` and cite the `file:line` you rely on. Routing, middleware and Inertia are in `laravel-rust-http`.

## Rules for package code

`AGENTS.md` (Rules) sets them. In these crates they mean:

- **No internals.**
  - Never use a `#[doc(hidden)]` or `__`-prefixed item, or anything private to the framework's crates.
  - Halogen writes the `"url.intended"` session key itself, reads a renderer's files from `Renderer::DIST` in debug (U47), and reads a model's key from its JSON under `HasKey::KEY_COLUMN` (`model_column.rs`).
- **No driver.**
  - `halogen` enables laravel-rust's `database` feature alone. The host's driver feature completes it.
  - A command on the crate alone takes a driver: `--features laravel-rust/database-postgres`.
  - `rust/deny.toml` bans the driver crates and `halogen-react` from `halogen`'s graph.
- **No UI framework.** `halogen` reaches a renderer only through the `Renderer` trait. The root `npm run neutrality:check` greps its code, comments, stubs and tests for a framework's name.
- **The dependency is named `laravel`.** `laravel::embed!` expands to `::laravel::…`.

Database code splits by what it depends on:

- **Every model:** generic over `laravel::model::Model` in `halogen`.
  - `model_column.rs` implements `ModelColumn`, `HasRelation`, `HasKey`, `HasQuery` and `StoredRecords` for every `#[model]`, so a host's model needs nothing beside it.
  - `model_database.rs` holds the model's connection, a write's transaction, the settling of its stored files and a text search's condition, worded for each engine from the connection's driver.
- **One resource:** generated in the host crate by `#[halogen::resource]`, whose emitters are in `rust/halogen-macros/src/resource/` (`tenancy.rs`, `list.rs`, `query.rs`, `search.rs`, `saving.rs`, `writes.rs`, `transactions.rs`, `doctor.rs`). The generated code reaches the shared helpers through `halogen::macro_support`.

## The panel's provider

`Panel<U, P>` is the service provider. `U: PanelUser` is its user, which every `Authenticatable + Serialize` type is (`panel_user.rs`), and `P: PanelId` names the panel.

`panel/` holds the builder by concern. `mod.rs` has `Panel` and the fields of `AnyPanel`. `auth.rs`, `assets.rs`, `branding/`, `features.rs`, `files.rs`, `http.rs`, `identity.rs`, `layout.rs`, `locale.rs`, `navigation.rs`, `notifications.rs`, `pages.rs`, `tenants.rs`, `ai.rs` and `abilities.rs` each hold their setters and their state. A new setting goes in the file of its concern. `ai.rs` holds the MCP server's, the API's, the assistant's, its conversations' and its screens'.

`panel/provider.rs` implements the provider. In short:

```rust
fn providers(&self, providers: &mut Providers) {
    providers.add(SharedServiceProvider);                                    // what the panels share, once
    self.plugins_providers(providers);                                       // each plugin's `providers`
}

fn register(&self, app: &mut Registrar) {
    app.builder::<PluginProviders>().add(self);                              // which the boot check compares
    let mut panel = self.with_plugins(Some(app.config()));                   // each plugin with its config section
    app.instance(panel.clone());                                             // handlers take Inject<Panel<U, P>>
    // … the renderer, the notifications' store, the broadcasts' and the activity log's listeners
    if panel.check().is_err() {
        return;                                                              // `boot` reports it; its routes could collide
    }
    // … the API's error responses, the bundle's route, the embedded modules' and themes' files
    app.routing().routes(move |route| crate::http::routes::routes::<U, I>(route, &routed));
}
```

- **What registers once.** Laravel registers a child provider of one type once, whichever parent adds it.
  - `SharedServiceProvider` holds what the panels share: Halogen's config, its `#[command]` and `#[listener]` functions, the view `halogen::app` and `Panels`. `HalogenServiceProvider<R>` adds it too.
  - What several panels build up is an `app.builder::<T>()`, which belongs to the application: `PluginProviders`, and `RoutedFiles`, the bundles and public files that have a route. Never use a `static` for it, since a process can hold several applications, as a test binary does.
- **Panels as types.**
  - `Panel::new(access)` is `Panel<U, Admin>`, whose ID is `admin`, and `.id::<Write>()` makes it `Panel<U, Write>`.
  - Every handler, middleware and route function is generic over the panel. A handler that a URL names serves one route alone, so each panel registers its own instantiations.
  - `Panel<U, P>` dereferences to `AnyPanel<U>`, which code that doesn't know `P` reads.
  - `.id` comes right after `Panel::new`. Pages, login pages, plugins and boot callbacks are bound to the panel they are added to, and the boot names what came before it.
- **The registry.**
  - `boot` mounts each panel into `Panels` (`panel/mounted.rs`), which refuses two panels of one user type with one ID, two on one domain and path, and two that keep their users' notifications in different models.
  - `panel::current::<U>()` finds the panel of the request, or of the request that queued the job, by the name in the hidden context. Without one it is the first panel of `U`. `halogen::is_panel::<W>()` compares that name with `W`'s.
  - `halogen:doctor`, `halogen:prune`, `halogen:openapi` and a discussion's delivery read `Panels`, so each panel's work runs under its own configuration.
- **Discovery.** `app.discover` finds Halogen's `#[command]` and `#[listener]` functions alike (`events.md`, Discovering tagged listeners). The undo's listeners are `#[listener(at_dispatch)]`, so they hear a run's events inside its transaction (`action/undo.rs`).
- **Pages and resources.**
  - `configured_resource(value)` takes a resource value, so one type may stand in the panel several times, each with its own slug. `resource::<R>()` is `configured_resource(R::default())`.
  - `page_with` and `custom_page_with` register a page with this panel's `PageOptions` (`page/options.rs`).
  - The first resource or page that names a cluster adds the cluster's page (`join_cluster`), so a cluster has no registration of its own.
- **Plugins** (`plugin.rs`).
  - `Plugin<U, P>` has a `Config` section, `providers` (the crate's own `ServiceProvider`, as any package's), `register` (any of the panel's setters) and an async `boot`.
  - The providers are collected before any configuration, from a panel whose plugins registered with their sections' defaults. A plugin that another adds under a setting fails the boot unless its provider is added whatever the setting says (`PluginProviders::problems`).
  - `BootChecks::sets` (`boot.rs`) reports a plugin that sets a setting of one value which the host or another plugin set.
- **The boot check** is `AnyPanel::check_with` (`boot.rs`). It joins the problems that the builders recorded with those of each concern's `problems` function and reports them all at once. `register` runs it without a configuration, `boot` with the final one, which locates the files disks and the public files. Add a check to its concern's `problems`.
- **After the check**, each plugin's `boot` runs, then the host's `Panel::on_boot` callbacks. An error from either stops the startup.
- **Commands before a panel.** `HalogenServiceProvider::<R>::new()` registers the commands with the renderer `R`, so `halogen:install` and the generators run in an application without a panel.
- **Auth.** A package can't register guards, so Halogen uses the host's session guard through `Auth<U>`, `Authenticated<U>` and `request.user::<U>()`. The session is global: a login to one panel is a login to the host and its other panels.

## Renderers

A renderer is an npm package that builds a bundle and a crate that embeds it and implements `halogen::Renderer` (`renderer.rs`). `halogen-react`'s `React` declares:

| Constant | `React`'s value | Who reads it |
|---|---|---|
| `ID` | `react` | Boot errors, asset modules' targets, the namespace `halogen-react` |
| `PATH` | `halogen_react::React` | `halogen:install` and `make:halogen-panel`, which write `.renderer::<..>()` |
| `PACKAGE`, `STYLESHEET` | `@halogenhq/react`, `@halogenhq/react/app.css` | The generators' install lines and `make:halogen-theme`'s import |
| `ASSETS`, `DIST` | `laravel::embed!("dist")` and the directory's path | The bundle's route, which reads `DIST` from disk with `APP_DEBUG` |
| `SHARED_MODULES` | Each specifier with its `runtime/*.js` entry | The import map |
| `EXTENSION` | `tsx` | The generators, and the manifest's keys of the pages |
| `PAGES` | `src/pages` | The preloads and prefetches: `Halogen/Resources/Index` is the manifest's `src/pages/Resources/Index.tsx` |
| `STUBS` | Each of the contract's names with its file in `stubs/` | The generators ([references/console.md](references/console.md)) |

- **The bundle's contract** is `app.js`, `app.css`, `fonts.css`, `manifest.json` and `version.json`, beside every shared module's entry. `version.json` is `{"schema": N}`, the schema version that the build wrote.
- **Choosing one.** `Panel::renderer::<R>()` erases `R` into `PanelRenderer`. The boot refuses a panel with no renderer, an ID that isn't a plain name, a bundle built for another schema version, a malformed `version.json`, and a bundle that lacks a file.
- **The route.** The first panel of a renderer registers its bundle's route. Two panels of one renderer share it.
- **The pages' chunks.** `PanelRenderer::chunks(component)` reads both lists of the root view from Vite's manifest, static imports alone. `preloads` has the chunks that `app.js` imports, then the first page's chunk and those it imports. `Halogen/Error` and a host's page add no chunk of their own. `prefetches` has what the panel's other pages import beyond them, without a guest's, the OAuth consent's or the error page. The manifest is read once, or on every call with `APP_DEBUG`.
- **The crate** depends on `halogen` with `default-features = false`. Its `dist` and `stubs` are CI's copies of what `packages/react` holds, and no pull request changes them.
- **Conformance.** `rust/halogen-react/tests/conforms.rs` runs `halogen::testing::assert_renderer_conforms::<React>()`: the boot's problems, a manifest entry for every page of `PageComponent::ALL` and every shared module, every stub, and `STYLESHEET` as a file of `PACKAGE`. It also compares the stubs with `packages/react/stubs`.
- **The fixture renderer.** `halogen`'s own tests boot panels with the static bundle in `rust/halogen/tests/support/renderer/`, which proves that the crate assumes no framework.

## The middleware stack

Panel routes register through `routing().routes()`, never `web()`. Under the host's web group, its Inertia middleware and the panel's disagree on the asset version and answer every visit with a 409. `mount` in `http/routes/mod.rs` builds the stack, outermost first:

| Middleware | Why it is there |
|---|---|
| `compression()` | tower-http's layer through `laravel::http::layer`, without `text/csv`, so that a streamed export leaves as it is written, and without `font/`, whose files are compressed already |
| `SendContentSecurityPolicy` (`csp.rs`) | The request's nonce, and the policy on every response, a `419`, a `423` and the maintenance page included |
| `EncryptCookies::except([..])` | The theme's and the sidebar's cookies, which the browser writes in plain text |
| `PreventRequestsDuringMaintenance` | Reads `halogen:down`'s marker before the session and the user |
| `WriteSession` | Marks a request that writes the session, and runs one of a session at a time through `BlockSession`, unless `without_session_lock` |
| `ReadSession` | Takes a request without that mark out of `StartSession` once the session has loaded, so that nothing is written back |
| `StartSession` | Before Inertia, which reads the session |
| `SessionLoaded` | Reads the user, hands a request that only reads over to `ReadSession`, and keeps a prefetch from the flash |
| `SessionEnded` | Answers a write or a request that only reads the session with a `401` when nobody is logged in. Outside Inertia, whose error page would replace an unsaved form, and before the CSRF check, which an ended session fails |
| `RequestContext` (`request_context.rs`) | The panel, the locale, the formatting locale and the time zone in the hidden context (`set_locale.rs`), then `LoggedIn` for a user whom a remember cookie brought back, before Inertia and the CSRF check, which may answer the one request that tells (`record_remembered_login.rs`), then the first page's light or dark class, from the cookies (`handle_appearance.rs`) |
| `inertia::middleware(HandleInertiaRequests)` | The root view, the version and the shared props |
| `PageResponse` (`page_response.rs`) | The navigation, shared once the route has answered (`share_navigation.rs`), then a held request's `503` page in place of the route (`maintenance.rs`), then `PreventRequestForgery`, whose `TokenMismatch` a visit gets as a toast (`page_expired.rs`) |
| `panel.http.middleware` | The host's `Panel::middleware` |
| `LimitUploads::megabytes(2)` | A multipart body outside the uploads and the imports, which set their own limits |

- **Order is a decision.** A middleware that answers on its own goes inside `SendContentSecurityPolicy`, so its response carries the policy. The framework's `Next::run` returns a later error already rendered, so whatever wraps it sees the response.
- **One middleware where the order allows.** Each middleware costs a debug build about 30 KiB of the request's stack in the framework's `Erased` and `Next`, whatever its own future, so parts that run side by side, and that no route leaves out on its own, are functions of one middleware: `RequestContext`, `PageResponse` and `AccountGates` ([Routes](#routes)). A part's error becomes its response (`authenticate::rendered`) before the part around it reads the response, as between two middlewares. What a route leaves out with `without_middleware`, such as `WriteSession`, `SessionEnded` and `LimitUploads`, stays a middleware of its own, and so does each middleware's future, built in a call of its own with `macro_support::boxed`. `tests/stack.rs` holds an action's request to 1,152 KiB, and the Backlog's row tells what of the depth is the framework's.
- **Who writes the session** (`http/middleware/read_session.rs`) is decided by the route and the request before the handler runs, since `StartSession` writes the whole session back after every request (U19, U61).
  - A route that only reads leaves `WriteSession` out, with `.without_middleware::<WriteSession>()`: a read that answers JSON, an upload, a channel's authorization. Do so for each such route that you add.
  - On any other route, a partial reload without `X-Halogen-Save-Session` and a Precognition request read. The renderer sends the header with a write and with a visit that the user starts on the page, such as a filter's. A whole page writes, since it ages the flash.
  - A request that only reads never sees the flash or the errors, sends no session or `XSRF-TOKEN` cookie and doesn't extend the session. A handler that writes the session there fails the request in tests and under `APP_DEBUG`. Code that may run in both asks `halogen::is_session_read_only`.
  - A gate that would remember the intended URL or flash a toast answers a partial reload with a `409` to the page's own URL instead (`intended.rs`).
- **A guest's route leaves `SessionEnded` out**, in the group with `.without_middleware::<SessionEnded<U>>()`: the login, the password reset, the sign-up, the second factor's challenge, the language, the host's `Panel::routes`, the lists that `guest_access` opens. Anywhere else a guest's write gets the `401`, which the renderer answers with a link to the login.
- **The session's lock** (`http/middleware/block_session.rs`) is Laravel's `Route::block()` for the requests that write.
  - It is a `cache::lock` named by the session ID's SHA-256, for `Panel::session_lock` and waited for `Panel::session_lock_wait`, 10 seconds each. The `cookie` driver takes none.
  - Past the wait it answers `423` with `Retry-After: 1`, a response rather than an error, which the renderer words in a toast.
- **Maintenance** (`http/middleware/maintenance.rs`) takes two places in the stack, because Inertia's middleware runs `share` first, and `share` loads the user whose table a migration may be changing.
  - `PreventRequestsDuringMaintenance` marks the request as held. `GET {panel}/{secret}` sets a 12-hour bypass cookie instead, which a later secret stops.
  - A held request reads no user. Code that runs before `PageResponse` reads the user through `request_user`, never `request.user`.
  - `PageResponse` answers it with `Halogen/Error`, or JSON, with the `Retry-After` and `Refresh` that the command was given.
- **The head** is `exact_title(brand)`, the template `%s · Brand`, and `noindex, nofollow`, through the group's `with_head`.

## Routes

`http/routes/mod.rs` registers every route of the panel. Read it before you add one: the order is what lets a fixed segment win over a parameter beside it.

**Outside the stack**, each with its own throttle, and a body limit where it takes a body:

| Route | With |
|---|---|
| `GET /.well-known/oauth-protected-resource{panel}/mcp`, `POST {panel}/mcp` and a tenant's `/mcp` | `Panel::mcp` |
| `GET /.well-known/oauth-authorization-server{panel}`, `POST {panel}/oauth/{token,revoke,register}` | `Panel::oauth` |
| The HTTP API with its OpenAPI document (`api/routes.rs`), under each tenant in a panel with tenants | `Panel::api` |
| `GET {panel}/lang/{locale}.js`, on a tenant domain too | Always: a locale's messages ([references/assets.md](references/assets.md)) |
| `GET {panel}/ready` | `Panel::readiness_route` |
| `POST {panel}/csp-reports` | `content_security_policy_report_to_panel` |

The MCP endpoint, OAuth's `POST`s, the API and the probe run `ReportMaintenance`, since no bypass cookie reaches them. A panel with `without_ui()` registers these alone, but the messages and the CSP reports.

**Inside the stack**, in this order:

1. The web app manifest, `PUT /locale`, and the host's and the plugins' `Panel::routes`, which a guest reaches.
2. The guest pages and social login behind `RedirectIfAuthenticated`, and the email change's revert link.
3. The logout, the verification prompt and impersonation's stop behind `Authenticate` and `auth_middleware` alone.
4. The multi-factor challenge without a group of its own, since it reads the pending login from the session, and the factors' management behind the gates but the required set-up, `AccountGates::without_set_up`, with a recent confirmation, for which a login stands in the set-up that the panel requires.
5. With `guest_access()`, the resources' readable routes behind `AllowGuests` and the gates.
6. Everything else behind `Authenticate`, `auth_middleware` and the gates.

**The gates** are one middleware, `AccountGates` (`http/middleware/account_gates.rs`): a verified email address, the second factor's challenge, the second factor that the panel requires and a recent password confirmation, in that order, the first three in the order that Go checks them. The challenge, the set-up and the logout are exempt from the gates that lead to them. Where the panel has no `auth_middleware`, `Http::auth_middleware` is `None` and `AccountGates` lets the user in itself, through `Authenticate::admit` or `AllowGuests::admit`, which hand the admitted request to the gates in place of the rest of the stack (`admitted` in `http/routes/mod.rs`).

The sixth group holds the home, the password confirmation, OAuth's consent, the broadcasts' authorization and `authenticated_routes`, then the panel's pages: the account's routes, the assistant's conversations and the saved screens ([below](#the-toolbox-the-assistant-and-its-screens)), the activity page, the global search, each page's own routes (`AnyPage::routes`), the resources, the signed links, and the clusters' prefixes. In a panel with tenants the pages move under the tenant ([references/tenants.md](references/tenants.md)). Its fallback keeps an unknown path from the host's.

- **Reserved segments.** `PANEL_SEGMENTS`, `RECORD_SEGMENTS` and `TENANT_ROOT_SEGMENTS` list what no resource, record page or tenant slug may take, such as `assistant` and `screens`. A route that adds a fixed segment adds it there.
- **Resources** answer at `/{resource}`, which `AnyPanel::find` resolves by slug. `collection_routes`, `record_routes` and `record_page_routes` register once for the resources and once under `/{parent}/{parent_key}` for a nested one.
  - `Segments` joins a nested route's parameters into the slug `{parent}/{key}/{resource}`, so one handler serves both.
  - The parent is found in its resource's scope and checked under its policy, then kept in the hidden context (`resource::bind_parent`), from which `nested_parent(slug)` builds the URLs.
- **JSON of one record.** `GET …/{key}/expansion`, `…/{key}/record-view` and `…/{key}/action-modal` answer an expanded row, a View modal and an action's modal as uncached JSON rather than as Inertia props.
- **Clusters.** The resource routes register again under each cluster's prefix with `InCluster(slug)` (`cluster.rs`). `AnyPanel::find` reads it back, so a cluster's resource answers under its prefix alone.
- **Signed links.** An export's stream and an action's download sit behind `ValidateSignature` at `/{resource}/…/{token}`, with a cluster's whole slug in that one segment.
- **Precognition.** A save or an action that validates as the user types adds `HandlePrecognitiveRequests` (`http/precognition.rs`), and never Laravel's `.precognitive()`, which answers before the write path that validates. It takes the `Precognition` header out, since Laravel refuses one on an unmarked route with a `400`. A middleware outside it asks `request.is_attempting_precognition()`, and a handler inside it reads `Precognition::current()` into the `Write` that it makes, as `Write::sent(kind, values, Precognition::current())`. The engine reads the write's check alone, and the door's `check_create` and `check_update` make theirs with `Write::checking`. A live field's `form-state` shares its throttle through `precognition::throttle()`.
- **Pages.**
  - A schema page registers its `GET` and its header actions, its `PATCH` with form actions, form state and options when it has a submit, and its discussion when it has one.
  - A custom page registers its `GET`, its header actions and one `POST {page}/{handler}`, whose `custom::handle` finds the page's `PageHandler` by name (`custom/handler.rs`) and runs it in the panel's transaction.
  - A dashboard registers its `GET` at its slug, the empty slug being the home, with its filters' options and its header actions.

**Handlers** are named functions, never closures, so they show in `route:list` and work with `route!()` and `Redirect::intended`. One handler may serve several paths, but `url::route(handler, ..)` then fails. Every handler that a panel's page reaches takes `Params<Segments<T>>`, which drops the route's `tenant`.

## The request's context

State that the code after a middleware reads goes in the hidden context (`laravel::context::add_hidden`), which a job inherits and no response shows: the panel and its URL, the locale, the formatting locale and the zone, the tenant, the toasts sent so far, the cluster, a nested resource's parent, the write's origin and an undoable run's changes. State that only the same request may read goes in the request's extensions, as the tenant's record and maintenance's hold do.

- **Reading it.** Halogen reads `i18n::locale()`, `i18n::timezone()`, `panel::current`, `is_panel` and `tenancy::current`. Host code reads `halogen::i18n::timezone()` and `halogen::tenancy::key`. Never read the machine's zone or the browser's.
- **The catalogs' translations** that `Panel::catalog_translations` gives stay out of the hidden context, which a job's payload would copy. `AnyPanel::translating` runs work in a `tokio::task_local!` scope that `Label::text` and `Catalog::message` read: `RequestContext`, the API's middleware, each MCP call and each queued run enter it, and work in a task or a body stream of its own takes the caller's with `i18n::carrying_translations` or `carrying_translations_through`.
- **Outside a request** no panel is current, the zone is UTC and no tenant is identified. A reader checks `laravel::context::Context::current()` first.
- **Queued work** carries its `Workplace` (`workplace.rs`): the panel, its URL, the tenant and the origin of the writes.
  - `Workplace::current()` goes in the job's payload, and the job starts with `enter()`, or with `authorize(&user)`, which checks the panel's access and the tenant's membership again.
  - The framework hands a job its dispatcher's context, but a test runs one in a context of its own. Any queued work that Halogen adds carries a `Workplace`.
  - `scope(..)` puts the caller's context back, for work that shares it.
- **Between requests**, state goes in the framework's cache with an expiry, beside the user it belongs to, and is taken once: an undo goes on only when its `cache::forget` removed the entry.

## Inertia from a package

`HandleInertiaRequests` (`http/middleware/handle_inertia_requests.rs`) is the panel's own `inertia::Middleware`:

- **`root_view`** renders `resources/views/app.html`. Its head holds, in this order, the import map and the asset modules' preloads, `fonts.css`, the page's stylesheets, the branding's nonced `<style>`, the shell's first paint, the preload of the page's messages, the first page's preloads, `app.js` and the other pages' prefetches. The shell draws the navigation's icons from the `iconNodes` of its groups, and leaves a place where only the renderer or the host's module has the drawing. A page that the server rendered, as `RootPage::ssr()` tells, has its own markup and no shell.
- **`version`** is `AnyPanel::asset_version`, which folds the content hashes of `app.js`, `fonts.css`, the stylesheet or the host's theme, the asset modules, the theme presets and the extra stylesheets. Never leave it `None`, whose default is the host's Vite hash.
- **`share`** runs on every request, partial reloads included, ahead of the route's own middleware. What depends on the route's tenant or handler is a closure that resolves as the page renders.
  - `panel` is the typed `schema::Panel` and `auth.user` the typed `schema::PanelUser`, never the model as it serializes. `panel.catalog_url` names the messages of the request's locale.
  - Only a user whom the panel admits gets the user's data. `panel_access` runs the access rule once per request, for `share` and `Authenticate` alike.
- **`configure`** encrypts the history unless `without_history_encryption()`, and the logout clears it. It also turns the framework's SSR gateway off for a panel without `Panel::ssr`, so that `INERTIA_SSR`, which is the application's, sends only the panels that ask for it.
- **`error_page`** is `Halogen/Error`.

### Typed pages

Every handler renders a `halogen_schema::PageComponent` with a type of `halogen_schema::props`, which `contract/v1/pages.schema.json` describes. A new page brings its variant, its props type, its definition in the contract and the renderer's file under `PAGES`. Every page goes to the SSR server of a panel with `Panel::ssr`, so call `.without_ssr()` on a page that the server never renders: a guest page, the error page and a custom page.

- **Headings.** A resource's page sends `heading`, the parts that the resource's hooks word for the user. A record's title travels with it under `schema::RECORD_TITLE`, `$title`.
- **Icons.** A prop that names icons carries their drawings, as `contract/README.md` says. `icon_nodes::of(&value)` (`icon_nodes.rs`) finds a value's by the contract's names of properties, and `icon_nodes::prop(..)` makes the page's `iconNodes`, which a partial reload that leaves it out never collects. A prop that loads by itself fills a map of its own. `recordIconNodes` reads only the columns whose closures may name an icon and the states of the record actions.
- **Breadcrumbs.** A record page and a relation page send theirs. A crumb that the user may not open has no URL.
- **Sub-navigation.** An entry shows only when the user can open it, and the handler checks again. `subNavigationBadges` loads after the page.

### Props on demand

A visit computes the props it asks for and no others (D33):

- **Closures.** A prop that reads more than the panel and the user is `inertia::lazy`, `optional` or `defer`. What authorizes the page still runs in the handler, so a partial reload of a page that the user may not see fails too.
- **A prop that the URL asks for** is lazy when the URL opens it and optional otherwise, as a simple resource's `recordModal` under `?create=1` or `?edit={key}` (`record_modal_prop` in `http/handlers/resources.rs`).
- **One value for several props** goes through `http::memo::once`, on the framework's `laravel::once_for`.
- **`once` props** hold what the browser keeps between visits: the navigation, the user menu and a resource's schema, each under a hash (`hash.rs`), never a value of the process, so that every instance of a deploy agrees on the key. Records never go in one.
  - The navigation's are built to be hashed, in `PageResponse`, which shares them once the route has answered, inside the tenant's and the access checks, and leaves a partial reload alone (`navigation/props.rs`).
  - A schema is hashed before it is built, by what decides it (below).

### What a request answers once

A resource's schema depends on its declaration and on what the request may see of it. `ResourceSchema` (`resource/capabilities.rs`) keeps the two apart, so that a reload of the bell builds no schema and no policy is asked twice:

1. **The answer.** `table_answer` and `schema_answer` ask the policies and run each closure that reads the user or the request. What they find is data: `TableAnswer` and `SchemaAnswer` in `resource/answer.rs`. The request keeps it, so the list, its counts, its exports, its actions, the HTTP API and MCP read one answer. A reader of the table's rows takes the `UserTable` and never asks for a column's access itself.
2. **The schema.** `table_schema_for`, `schema_for` and `form_schema_for` build from an answer and the declaration. They take no user and read nothing of the request but its panel and locale.

A page's `PageAnswer` adds the form's access, what the record hides of the infolist and whether the list is live. `schema_prop` (`http/handlers/resources.rs`) sends the schema under `PageAnswer::key`, a hash of the resource's `revision` (the declared schema), the panel, the locale, the form's defaults and the answer, and builds it only for a browser that lacks the key.

**Whatever shapes the schema is in the declaration or in the answer.** A closure that `schema_for` ran would show one user's schema to another under the same key. When an input has no value that names it, put its output in the answer. `rust/examples/demo/tests/panel/schema_keys.rs` proves the rule over The Forge's personas and locales.

A `GET` or `HEAD` asks what a policy or a page says of the user alone once: `decided_once` (`http/user_decisions.rs`) keeps the answer in the request's memos by user, tenant, panel, resource or page, and ability. `user_decisions::enter` marks the request, for the panel's pages and the HTTP API. A write has no mark and asks each time, since a policy may count what the write changed. A check that skips `Policy`, `page::authorize` or `dashboard::authorize` asks again.

A record is read once too:

- **`reading(user, &record, future)`** (`resource/decisions.rs`) keeps what the policy says of that record to that user while `future` runs. `decided` is the check that looks there first, and the generated `allows` goes through it.
- **`ReadRecord`** is the record that a page read, with those answers. The page's `Seen<PageReader>` hands it to the page's other props, the relation managers, the sub-navigation, the heading, the timeline and the discussion. None finds the record again, and one that asks the policy does so inside `ReadRecord::reading`.
- **`Seen<R>`** (`resource/seen.rs`) is a record as its reader sees it, which only the engine makes. `view_record` and `edit_record` return a `Seen<PageReader>`, whose values the record's own form access or its infolist has narrowed already, and `UserRecords` reads a `Seen<ProgramReader>`, without what the exposure keeps out. A handler hides no field itself, and a page's record never reaches a program's answer: `tests/ui/record_of_another_reader.rs` proves it.
- **`Unseen`** (`resource/unseen.rs`) is what a reader doesn't see of a record, whatever leaves it out: a form's access, an infolist's, an exposure's excluded fields, the related records' policies, or what any part of the panel hides, which a program's own values and the timeline start from.
- **A write asks again.** It finds its record under the lock, outside any reading, since the record may have changed.

### Toasts

`Notification::send()` (`notification/mod.rs`) keeps the request's toasts in the hidden context and flashes all of them again under `toasts`. Without Inertia's middleware, as in an import's job, it does nothing. Never flash a toast under another key.

- `NotificationAction` (`notification/action.rs`) is a toast's action. An undoable run's is named `undo` in every language and posts to the run's undo.
- The other flash keys are `schema::Flash`'s fields, such as `conflict`, a save that another overtook.

## Requests and validation

- **Bodies.** `Request`, `Valid<T>`, `ValidRequest<T>` and `Json<T>` read the body, so each is the handler's last argument. Only a middleware sees the body unread, until it calls `load_input`.
- **Authorize, then validate.** A handler whose checks come first takes `Request` and calls `request.validate::<T>()` once they pass, so a user whom the policy refuses gets a `403` whatever the input.
- **Passwords.** Parse a struct with `Password` fields first, which scrubs them from the old input that an error flashes back.
- **Shapes known at run time.** Validate a map with `Rules::new().field(name, [Rule::…]).validate(&map).await?`, adding `.sometimes(name)` for a partial update. Read a raw query with `form_urlencoded::parse`. Raise an error of your own with `InvalidInput::new().with(field, message)`.
- **Parameters.** A middleware reads `request.current_route()?.param(name)`, which covers a domain's too. `request.model::<M>(name)` finds a record by the route's field.
- **`laravel::db::Value::from(x)`** fails with E0275. Write `let value: Value<'static> = x.into();`.
- **Policies** are functions that implement `laravel::auth::Ability`, sync or async. A check is `.check(..).await?`, then `.authorize()?` for a `403` with the policy's message, or `.allowed()`.
- **A refusal** answers a request that `expects_json()` with a status, and any other with a redirect to the page that resolves it, after a toast where the user needs to know why.
- **Errors.** An `InvalidInput` raised with `?` sends an Inertia visit back with the error bag, and answers JSON with `422 { message, errors }`.

## The toolbox, the assistant and its screens

A program acts as a user of the panel, never as a service account (D48). The MCP server and the assistant reach the panel through one toolbox, and the screens resolve through its reads.

### The toolbox

`ai/tools/` holds the tools, `Toolbox { panel, user, grant, actions }` for one user within a credential's `Grant`. Each tool is a door into the panel's own reads, writes and actions, as the pages run them, and holds no query or write of its own.

- **One access check.** `ai::can` (`ai/access.rs`) asks the resource's `fn ai`, its `AiAccess`, then the grant, then the policy method that the panel calls for the same operation. A closed resource and a record outside the user's scope answer "not found" alike, so neither shows.
- **The caller confirms.** A write asks its caller's `Approval` past the resource's gates, so a call that the user refuses spends nothing. The MCP server's `Confirmation` (`mcp/confirmation.rs`) asks before what can't be undone. The assistant's `Answered` asks before every write and offers the undo of an action's toast.
- **The wire.** The tools' names, schemas and errors are `docs/shared/ai-tools.md`'s, the same in Go. A refusal that the model can correct is a `ToolError`, with the fields that it names.

### The assistant

`Panel::assistant(Assistant::new())` turns it on, from the host alone, and `Panel::conversations::<C>()` keeps its conversations in the host's tables, `#[derive(halogen::ConversationStore)]` over two models. `assistant/` holds it:

| File | Holds |
|---|---|
| `mod.rs` | `Assistant`, its setters and limits: who may open it, the rate, the day's tokens, the steps, the retention, the instructions, the actions on no record |
| `settings.rs`, `provider.rs`, `providers/` | The config section that `AI_PROVIDER` names, as a `ProviderTarget` of Laravel's AI SDK; a step as the run and its stored steps hold it; and the adapter that asks `laravel::ai` for one step, with the tools as client tools, two retries before the first event and the idle timeout. A host's own provider is the SDK's `TextProvider`, under `custom_provider` |
| `conversation.rs` | `Assisted`, one user's conversations: their reads, a message's checks and its run's start, following and stopping one |
| `store.rs` | `ConversationStore`, what the derive implements, and the rows |
| `run.rs`, `steps.rs`, `calls.rs` | A run's steps, what each step sends the model, and its calls through the toolbox and the assistant's own tools |
| `stream.rs`, `transcript.rs` | The AI SDK's UI message stream, and the chunks that rebuild a message from its row |

- **A run outlives its request.** `Run::start` hands the run to `laravel::task::background` under `Origin::Assistant`, so every write that it makes names its conversation. The answer's row is its log: the run writes it as each part ends and once a second, each time on the condition that it is still running. The request that started it reads its chunks over a channel, and any other request on any server follows the row once a second (`stream::follow`). A stop turns the row stopped from any server, which ends the run at its next write.
- **One run at a time.** A message while a run goes on is a `409`, and one sent while proposals wait declines them. A row that stays silent for 30 seconds reads as interrupted.
- **Every write is a proposal.** The step ends on a write and keeps its `ProposalRecord` for 60 minutes. The user's answers at `/approvals` run each approved call through the toolbox, whose checks run again.
- **The tools of a step** come in a fixed order, so a provider's prompt cache holds them: the toolbox's that the user reaches, then `show-screen`, then `get-shared-context` when the message shares something, and `suggest-edits` when it shares a form. Halogen's instructions come first, then the host's.
- **What the browser reads.** `panel.assistant` is shared only with a user whom the assistant admits, under a tenant in a panel with tenants and never under impersonation (`handle_inertia_requests.rs`). The conversations' routes (`http/routes/assistant.rs`) leave `WriteSession` out, since a run's stream lasts, but for a call's screen, a whole page that ages the flash. `docs/shared/assistant-protocol.md` is their wire, and `conformance/assistant/streams` the runs that both editions stream the same.

### Screens

`show-screen` composes a screen of tables, figures, charts, records, widgets and text, and `Panel::screens::<S>()` keeps the saved ones, `#[derive(halogen::ScreenStore)]`. `screens/` holds it:

- **A screen is a query, never data.** `resolve.rs` reads each part as its viewer through the toolbox's reads, as `list-records` passes them, so a shared screen never shows what the viewer may not read. Its `Faults` carry each part's path, which the model reads as `invalid`. A saved screen's part that its viewer can't read shows `screens.part.unavailable`.
- **Its limits** are the contract's and `resolve.rs`'s constants: 12 parts, 1 to 6 figures a stats part, a chart's groups past 49 joined as Other, and a table's page clamped to its list's sizes.
- **Only its owner changes it** (`http/handlers/screens.rs`). A save copies a call's screen or a screen that the user may open as their own, private and unpinned. `screen_calls.rs` answers a conversation's screen, and `screen_parts.rs` a saved part's data.
- **The sidebar** has one Screens item with the pinned screens under it (`navigation/build.rs`).
- **Tests.** `halogen::testing`'s `resolve_screen` resolves one with no conversation and no provider, as Go's `halogentest.ResolveScreen`.

## The guest pages

The login and the password reset are typed pages (`auth/pages.rs`), and so is the sign-up (`auth/registration.rs`).

- **Types.** `Login`, `RequestPasswordReset` and `ResetPassword` each have a `Data: Input`, a `form` built from the panel's fields, and an `authenticate` that checks the request first. `PanelLogin<U>` and its siblings are the panel's own. `without_login()` leaves the login to the application.
- **Routes.** The panel holds each kind's `AuthRoutes`, a `fn(&mut Router, &AuthSlugs)` generic over the page type, such as `routes::<Q, P>` in `http/handlers/auth.rs`. The slugs come from `Panel::login_route_slug` and its siblings.
- **Validation** goes through `auth::validate`. A guest's form has no table, so a `unique` field names its column with `unique_in`.
- **The login** counts each failure against the login from that address and against the address, whose attempts take turns under a lock. `auth::login_key` folds case and accents in every key made of a login, as Laravel's throttle does. The login checks the panel's access before it logs in, begins the multi-factor challenge when the user has a factor, and goes `Redirect::intended(dashboard::show::<U, P>, ())`.
- **The reset** takes an email address whatever `LOGIN_FIELD` is, as Laravel's `Passwords` does. A user whom the panel denies ends the link's callback with an error, so that Laravel forgets the token and dispatches no `PasswordResetLinkSent`.
- **Laravel's events** fire beside Halogen's, each once. The guard dispatches those of its own calls, and `auth::Attempt` and the sign-up the rest: `AttemptingLogin`, `LoginFailed`, `LoginThrottled` and `Registered`.
- **A check that can be wrong** counts before it runs, with `rate_limit::attempt`, or takes turns under a `cache::lock` when only a wrong answer counts. A check, then a hit, lets requests sent at once outrun the limit.
- **Throttling** answers with `throttled(..)`, an `InvalidInput` on the login's or the email's field, so the page keeps its form.
- **Equal answers.** The login and the reset wait out `Panel::timebox`, and a reset link that failed to queue is reported and answered as sent, so the reply never tells who has an account.
- **A guest without a login page** goes to `laravel::auth::Authenticate`, which sends them to the application's. That page isn't Inertia's, so an Inertia `GET` gets `inertia::location` first.

## Before you finish

- A route, middleware or shared prop that the browser sees has an HTTP case or a feature test in The Forge (`testing-halogen`). An assistant's run is scripted with `app.fake_assistant()`, never a provider.
- A change to what the panel emits changes `contract/v1` in the same commit.
- A setting that can be wrong has a boot problem that names the setting and the fix.
- A public item has a doc comment, since the crates warn on `missing_docs`.
