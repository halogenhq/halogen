---
name: writing-laravel-rust-packages
description: Use when working on Halogen's Rust packages, especially the panel provider, plugins, resource engine, record access, middleware, routes, Inertia props, accounts, jobs, API, MCP, assistant or screens. Covers the renderer crate, embedded assets, catalogs, tenants, billing, commands and generators. Use halogen-components for builders and features that cross the wire.
---

# Writing Halogen's packages for Laravel for Rust

Start with the host's registration. A panel is a Laravel service provider. It collects the declarations of the host and its plugins, checks them together and mounts the routes. A request selects one panel, one user or guest and, where applicable, one tenant. Follow those choices all the way to the values that leave the server.

Work in the Cargo workspace under `rust/`. Paths such as `panel/provider.rs` start at `rust/halogen/src/`. The other crates are `halogen-macros` for code generated in the host, `halogen-schema` for the wire and `halogen-react` for the renderer.

| For this work                                                | Read                             |
| ------------------------------------------------------------ | -------------------------------- |
| Tenant ownership, domains, membership and billing            | [Tenants](references/tenants.md) |
| Serving the bundle, themes, asset modules and the import map | [Assets](references/assets.md)   |
| Cargo features, config, commands, stubs and migrations       | [Console](references/console.md) |
| Builder names, resources, pages and their rendering          | `halogen-components`             |
| The npm workspace, bundle and copies                         | `halogen-frontend`               |
| Fixtures, assertions and CI jobs                             | `testing-halogen`                |
| The same package feature in Go                               | `writing-halogen-go-packages`    |

## Package boundaries

Use the framework revision in `rust/Cargo.lock`. The workspace declares `laravel-rust` 0.4.0 and patches it from the framework's `0.x` branch. From `rust/`, run `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs` to locate the resolved guides. Start with `packages.md` and `container.md`. For a request read `routing.md`, `middleware.md`, `requests.md` and `inertia.md`. For work outside a handler read `events.md`, `context.md` and `queues.md`. Check details against the source beside the guides and cite the file and line.

- Use Laravel's public API. Leave `#[doc(hidden)]` and double-underscore names alone. The library path is `laravel`, which expansions such as `laravel::embed!` expect. Look at how Halogen stores `url.intended` or reads a model's key under `HasKey::KEY_COLUMN` before reaching into framework code.
- The normal dependency of `halogen` enables `ai` and `database`. The host selects a database driver. A CI job that needs one for the crate alone can supply `--features laravel-rust/database-postgres`. Check feature changes against `rust/deny.toml` and [Console](references/console.md).
- Keep UI framework names inside renderer crates and the places that `AGENTS.md` exempts. The neutrality check covers comments, tests and stubs too. Code in `halogen` deals with the `Renderer` trait.
- Put shared model operations in the package. `model_column.rs` connects a Laravel model's columns, relations and keys to Halogen. `model_database.rs` obtains its connection, runs transactions and selects SQL for text and JSON by driver. Generate only the part that needs a concrete host type. The emitters for `#[halogen::resource]` live in `rust/halogen-macros/src/resource/`, including `engine.rs`, `query.rs`, `saving.rs`, `writes.rs` and `tenancy.rs`. Generated code calls the package through `halogen::macro_support`.

## The panel's provider

`Panel<U, P>` implements `ServiceProvider`. An `Authenticatable + Serialize` user implements `PanelUser`. The panel ID is a type implementing `PanelId`. The default is `Admin` with ID `admin`. Change it with `.id::<Write>()` immediately after construction. A page, login page, plugin or boot callback already bound to the other panel will cause a boot problem.

Handlers take `Inject<Panel<U, P>>`. Keep the ID parameter through routes and middleware so that panels using the same user model can register distinct handlers. Code that only needs settings can borrow `AnyPanel<U>` through the panel's `Deref`. Share the underlying `Arc<AnyPanel<U>>` with lazy props and relation tabs. Cloning a panel handle shares the settings until a builder mutates them.

Use `panel/mod.rs` to find the state and `panel/any_panel.rs` for operations on the shared panel. Put a setter beside its concern, for example `panel/auth.rs`, `panel/http.rs`, `panel/pages.rs`, `panel/locale.rs` or `panel/ai.rs`. Follow the setting through these stages in `panel/provider.rs`.

1. **Collect providers.** `providers` adds `SharedServiceProvider` and calls `plugins_providers`. Laravel registers a shared child provider once. It discovers config, commands and listeners, adds `Prune`, registers the `halogen` view namespace and binds the panel registry and the assistant's `Answering`. An application can register `HalogenServiceProvider<R>` before it has a panel so that the installer and generators have a renderer.
2. **Configure the panel.** `register` records providers in `app.builder::<PluginProviders>()`, applies `with_plugins(Some(app.config()))` and fills a missing brand from the application name. It binds the renderer when present, the configured panel and the password check. It registers the selected notification store and the listeners for broadcasts and activity.
3. **Mount routes only for a valid declaration.** If `check()` fails, return from registration. A route collision would obscure the report at boot. Otherwise install the API error responder where applicable, register assets and public files, add the configured WebSocket origin to the routed panel's policy and use `app.routing().routes(...)`. Track routed namespaces and URLs with `app.builder::<RoutedFiles>()`. Application state in a static would leak across applications in a test process.
4. **Check the final configuration.** `boot` resolves the registered panel, attempts to mount it in `Panels` and calls `check_with_plugins`. `check_with` in `boot.rs` combines the builders' problems with each concern's checks, including disks and public files. Report the setting, its owner and a fix. Once the checks and mount succeed, run each plugin's async `boot` followed by the host's `on_boot` callbacks. Propagate errors.

### Panel identity and registration

`panel/mounted.rs` checks IDs per user type and paths per domain. Two panels that persist notifications must agree on the notification model. The registry also lets `halogen:doctor`, `halogen:prune`, `halogen:openapi` and discussion delivery find the configuration that owns the work.

The hidden context identifies the current panel. Inside the package use `panel::current::<U>()`. A host can use `halogen::panel::<U>()` and `halogen::is_panel::<Write>()`. Without a panel name the lookup falls back to the first panel for that user type. Make the identity explicit when passing work between panels or dispatching a job.

- `resource::<R>()` registers the default value. Use `configured_resource(value)` for a declaration registered under several slugs. Look up a registration by its slug, since its type alone cannot distinguish them.
- `page_with` and `custom_page_with` take panel-specific `PageOptions`. The first member of a cluster brings in its page through `join_cluster`.
- The panel uses the host's session guard. A user authenticated through one panel has a session in the application and the other panels. Check admission to each panel separately.
- Discovery finds tagged listeners as well as commands. When a listener must see an event inside the transaction, follow the undo listeners in `action/undo.rs` that use `#[listener(at_dispatch)]`.

### Plugins and resource additions

`Plugin<U, P>` in `plugin.rs` names its `Config` and can supply providers, register panel settings and perform work at boot. Provider discovery runs with the sections' defaults. Registration runs with the resolved sections. If one plugin conditionally installs another, make sure any required provider is present during discovery. `PluginProviders::problems` compares the two passes. Use `BootChecks::sets` for a setting that only one plugin or the host may supply.

In `panel/http.rs`, `with_plugins` drains the queue of plugins, including those that plugins register. Only then does it apply `Panel::resources_with` callbacks to the complete set of resources. Each callback receives the identity and the accumulated `ResourceAdditions`. Return the additions unchanged for a resource you skip.

Follow `resource/additions.rs` into `ResourceCapabilities::add`. A `DeclaredResource` holds its own `added` actions and columns beside the `filtered` tables. Nested registrations and lenses carry both. Check `resource/declared/added.rs` when a change touches a schema answer, a list's row states, a page header, a modal or a bulk check. A panel action added this way runs by key through `ResourceIdentity`. Keep its dispatch distinct from a typed record action. A store accepts added actions and columns. An added `PanelFilter` on a store is a boot problem. See `rust/halogen/tests/resources_with.rs`.

## The resource engine

Start at the caller. A host asks `Resource::identity()` for metadata. To work on records it opens `panel.records(&user, slug).await?` and calls `list`, `read`, `create`, `update`, `delete` or `run` on `UserRecords`. The HTTP API and AI tools use the same operations. Keep internal capabilities out of host examples.

`resource/mod.rs` declares modules, re-exports their items and defines `BoxFuture`. Find a change by what it affects.

| Concern                                              | Files under `resource/`                                                                                                                                 |
| ---------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Identity, capabilities and their implementations     | `capabilities.rs`, `declared/identity.rs`, `declared/access.rs`, `declared/schema.rs`, `declared/reads.rs`, `declared/writes.rs`, `declared/actions.rs` |
| Typed declarations and model abilities               | `declared/parts.rs`, `declared/typed.rs`, `declared/policy.rs`, `model_resource.rs`, `box_ability.rs`                                                   |
| Registration, labels, headers, parent and route keys | `configuration.rs`, `labels.rs`, `headers.rs`, `parent.rs`, `keys.rs`                                                                                   |
| Table input, scope restrictions and choices          | `table_query.rs`, `narrowing.rs`, `options.rs`, `lens.rs`                                                                                               |
| Attributes, read results and visibility              | `projection.rs`, `results.rs`, `seen.rs`, `unseen.rs`                                                                                                   |
| Write requests and replacements                      | `write.rs`, `replaced.rs`, `engine/writes.rs`, `engine/deletes.rs`                                                                                      |

Both a model and a record store supply a `DeclaredResource`. Its `ResourceParts` describe the resource, its `TypedResource` connects concrete types, and the engine works through `ResourceEngine` and `RecordSource`. Use `RecordFacts` for what every record supplies. Require `ModelFacts` only for a model operation such as a foreign key lookup, soft delete, translation or touch. Check an optional capability before calling it.

### A resource over a record store

Trace `StoreParts::with` in `store/declaration.rs` for the defaults, actions and boot checks. `StoreTyped<R>` in `store/typed.rs` implements the typed side. The store's generated policy denies guests. Keep common behavior in the engine and the following differences in the store.

- `StoreEngine` and `StoreSource` in `store/engine.rs` serve individual keys, batches, pages with or without totals, matching keys and counts. There is no database connection. Use the source for selections too. A store aggregate returns 422. Reject an atomic bulk run or a write preview that needs a transaction the source cannot supply.
- `StoreSave` and `StoreDelete` run the declared `StoreHooks` around the store's operations. A save supports Precognition. A simple resource can use `EditAction::save_with` in its modal. Reject that replacement at boot if the action opens the edit page.
- Ask `RecordVersions` for a version. A store uses `RecordStore::version`. Pass the version to `RecordSave::update` and handle `Stored::Stale` as `Saved::Stale`. Report the conflict and discard files staged for the losing write. The create, update and delete events carry changes to the form's fields. See `rust/halogen/tests/store_resource_hooks.rs`.

### A record as its reader sees it

The engine returns a `Seen<R>` for one of two sealed readers. It holds a `ReadRecord`, the values visible to that reader and the reader's extra parts. A handler consumes the result. **Never hide fields in the handler.** If a denied value escapes, fix the access decision or its application in the engine.

1. **Describe what must be left out.** `resource/unseen.rs` defines `Unseen`. A field can disappear whole or lose only fields of its items, one block type or a related record. Combining restrictions keeps the stronger one. `leave_out_of` also covers names derived from an excluded attribute or relation, such as `meta.seo`, `user__name` and `comments_count`. `FieldAccess::unseen` includes nested items. `EditForm::related_access` supplies the related policies' restrictions for `narrow`. Table access keeps column positions for the schema key.
2. **Read a page.** `ResourceReads::view_record` and `edit_record` return `Seen<PageReader>`. In `resource/declared/reads.rs`, a View page with an infolist gets its projected values, infolist access and lazy section keys. Otherwise a record's own form takes precedence, for example when locked or narrowed by related access. Fall back to the resource's form access for the member or guest. `Seen::page` applies the form exclusions to form values. If the page also needs the resource form for its schema, resolve it for that purpose alone.
3. **Use the same page read everywhere.** Follow `http/handlers/resources.rs` through Edit, View, the View JSON response and a simple resource's modal. Relation manager modals, the option edit form and collaboration's open check also consume the page read. Give the heading, sub-navigation, relation managers, timeline, discussion and AI access props the same owner. Use `values()` or `take_values()` for the visible data. Serializing the underlying model would bypass the reader.
4. **Answer a program.** In `records/mod.rs`, the ordinary read starts with what View showed. When the exposure excludes fields, `uncomputed` protects against computed values that might reveal them. A host representation instead goes through `Unseen::of` and the record's form access. `Seen::program` applies `Unseen::excluding` for the exposure. The internal `answer` accepts only `Seen<ProgramReader>`. Public `UserRecords::read` returns `RecordValues` with the key, title, attributes, version and related records. `rust/halogen/tests/ui/record_of_another_reader.rs` rejects substitutions in both directions.

Keep list rows as `IndexRecords`. The engine applies the user's table and the columns withheld by `Narrowing`. The activity log shows stored changes. It uses `Unseen` directly because there may be no current record. For values outside a page projection, `Unseen::of` compares the form, tables including lenses, expansions and infolist with what the viewer sees. Showing a masked value in one place cannot restore a name hidden elsewhere.

## Renderers

A host selects a renderer with `.renderer::<React>()`. `renderer.rs` captures the implementation of `halogen::Renderer` in a `PanelRenderer`. A panel with a UI needs a renderer, a valid ID and a complete bundle built for the panel's schema version. Check the constants against `rust/halogen-react/src/lib.rs` when changing the renderer contract.

| Constants               | How Halogen uses them                                                                                                            |
| ----------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `ID`, `PATH`            | The ID `react` identifies asset targets and the `halogen-react` namespace. Generators emit the Rust path `halogen_react::React`. |
| `PACKAGE`, `STYLESHEET` | The installer names `@halogenhq/react`. A generated theme imports `@halogenhq/react/app.css`.                                    |
| `ASSETS`, `DIST`        | The crate embeds `dist` with `laravel::embed!`. In debug mode the route can read the directory directly.                         |
| `SHARED_MODULES`        | Map each shared specifier to a runtime entry for the import map. Host modules must use the same instances as the panel.          |
| `PAGES`, `EXTENSION`    | Resolve `Halogen/Resources/Index` to the Vite manifest entry `src/pages/Resources/Index.tsx`.                                    |
| `STUBS`                 | Pair each generator's stub name with its embedded source. Keep the names in sync with the generator contract.                    |

The browser bundle contains `app.js`, `app.css`, `fonts.css`, `manifest.json`, `version.json` and the shared entries. The `schema` member of `version.json` must match the wire version. Check server rendering separately against `ssr.js`. Panels using a common renderer share the bundle route.

Follow `PanelRenderer::chunks` when a request loads too much. The manifest supplies static imports. Preload the application dependencies and the first page with its dependencies. A host page and `Halogen/Error` add no page chunk. Prefetch the remaining panel page chunks, excluding guest pages, consent and the error page. Read the manifest again in debug mode so that rebuilding assets locally takes effect.

Keep `halogen-react` on `halogen` with default features disabled. CI copies the bundle and stubs from `packages/react` into the crate. Change the sources only. `rust/halogen-react/tests/conforms.rs` exercises `assert_renderer_conforms::<React>()` and checks the stub copies. The conformance assertion checks boot, page and shared module entries, stubs and the package stylesheet. Use the fixture renderer in `rust/halogen/tests/support/renderer/` for package tests.

## The middleware stack

Mount the panel with `routing().routes()`. The host's web group can bring a second Inertia middleware with a different asset version. That combination returns 409 on every visit. Read `mount` in `http/routes/mod.rs` from the outside in. Middleware implementations live in `http/middleware/` unless indicated.

| Order                                         | Responsibility                                                                                                                                             |
| --------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `compression()`                               | Wrap the response with the HTTP compression layer. Exclude streamed CSV and compressed fonts.                                                              |
| `SendContentSecurityPolicy` in `csp.rs`       | Create the request nonce and put the policy on responses including maintenance, 419 and 423.                                                               |
| `EncryptCookies::except`                      | Leave the theme, scheme and sidebar cookies readable by the browser.                                                                                       |
| `PreventRequestsDuringMaintenance`            | Decide whether to hold the request before anything loads the user.                                                                                         |
| `WriteSession`, `ReadSession`, `StartSession` | Decide whether to lock and write back, then let Laravel load the session.                                                                                  |
| `SessionLoaded`, `SessionEnded`               | Resolve the user, hand a read back to `ReadSession`, protect the flash on prefetch and catch an expired login before Inertia or CSRF can replace the page. |
| `RequestContext`                              | Set the panel and locale, record a remembered login and choose the first paint's appearance.                                                               |
| `inertia::middleware(HandleInertiaRequests)`  | Set the root view, version and shared props.                                                                                                               |
| `PageResponse`                                | Handle maintenance and request forgery and share navigation on the return path.                                                                            |
| `Panel::middleware`                           | Run the host's middleware inside the panel's protections.                                                                                                  |
| `LimitUploads::megabytes(2)`                  | Bound ordinary multipart requests. Uploads and imports have route-specific limits.                                                                         |

Keep a middleware that can answer early inside the policy layer. Laravel's `Next::run` gives its caller a rendered response even on a downstream error. Preserve that behavior with `authenticate::rendered` when composing several checks inside one middleware.

Each layer costs stack space in a debug build. Group checks with the same position and exemptions, as in `RequestContext`, `PageResponse` and `AccountGates`. Construct their futures in separate calls with `macro_support::boxed`. Keep an independently removable layer such as `WriteSession` separate. See `rust/halogen/tests/stack.rs` for the action request's stack budget.

### Session writes and concurrent requests

Decide before entering the handler whether a route can write the session. Laravel writes back the whole session. An overlapping read that writes an old snapshot could undo a user's change and keep an idle tab signed in.

- Mark read-only routes with `.without_middleware::<WriteSession>()`. Examples include JSON lookups, upload staging and broadcast authorization. In `read_session.rs`, a Precognition request and an Inertia partial GET without `X-Halogen-Save-Session` also bypass the write. The renderer requests a save for user-driven visits such as changing a filter. A full page normally writes so that the flash ages.
- A read-only request gets neither flash nor errors and sends back neither a session cookie nor `XSRF-TOKEN`. It cannot extend the session. Writing to it fails in tests and debug mode. Use `halogen::is_session_read_only` in code shared by both paths.
- `BlockSession` in `block_session.rs` serializes writers using a cache lock keyed by the hash of the session ID. The cookie driver skips the lock. `session_lock` and `session_lock_wait` each default to ten seconds. `without_session_lock` opts out. A timeout answers 423 with `Retry-After: 1` so that the renderer can explain the retry.
- For a missing user, `SessionEnded` answers 401 on JSON requests and on Inertia writes or read-only visits. The renderer can keep unsaved input on screen. Remove this middleware on routes that a guest must use. For a gate that needs to remember a URL or flash a toast on a read-only Inertia visit, follow `intended.rs`. An Inertia location response asks for the whole page so the gate can write there.

### Maintenance

`maintenance.rs` splits the decision from the response. `halogen:down` sets the marker. The early middleware recognizes a bypass at `GET {panel}/{secret}` and issues a twelve-hour cookie. Changing the secret invalidates that bypass. For a held request use `request_user` before `PageResponse`. A direct user lookup could hit a table during a migration, including from Inertia's `share`.

The later check can render `Halogen/Error` with status 503 or return JSON and set the configured `Retry-After` and `Refresh` headers. The program endpoints and readiness probe use `ReportMaintenance` without a browser bypass.

## Routes

Start in `http/routes/mod.rs`. Choose a route group by who may reach the handler, which state it consumes and whether it can run without the UI. Register fixed paths ahead of parameters. Reserve a fixed segment in `PANEL_SEGMENTS`, `RECORD_SEGMENTS` or `TENANT_ROOT_SEGMENTS` as appropriate.

### Outside the browser stack

| Registration                              | Endpoints                                                                                                                                |
| ----------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `Panel::mcp`                              | Protected resource metadata under `/.well-known/oauth-protected-resource`, the panel's MCP POST and the tenant endpoint where applicable |
| `Panel::oauth`                            | Authorization server metadata, token exchange, revocation and optional client registration                                               |
| `Panel::api`                              | HTTP API and OpenAPI document in `api/routes.rs`, including tenant paths                                                                 |
| `Panel::readiness_route`                  | `GET {panel}/ready` for the availability probe                                                                                           |
| UI messages                               | `GET {panel}/lang/{locale}.js` with a content hash in the query, also on a tenant domain                                                 |
| `content_security_policy_report_to_panel` | `POST {panel}/csp-reports` without session cookies or a CSRF token                                                                       |

Apply the endpoint's own throttle and body limits where needed. `without_ui()` returns after the program routes and probe, before registering messages, reports and browser routes. OAuth consent needs the signed-in browser group.

### Inside the browser stack

The group's head uses the brand, the title template `%s · Brand` and `noindex, nofollow`. Choose the smallest group that gives the handler its required checks.

1. Guests can reach the web app manifest, locale switch and `Panel::routes`. The host's routes keep the application's upload limit. Login, registration, password reset and social login use `RedirectIfAuthenticated`. The old email address's revert link works regardless of login. The multi-factor challenge can read a pending login.
2. Logout, verification and stopping impersonation require admission but must remain reachable before the gates they resolve. Logout also leaves out `SessionEnded`.
3. Password confirmation and factor management have their own group. `AccountGates::without_set_up` lets the user set up a required factor. Check recent confirmation on sensitive changes.
4. With `guest_access()`, readable resource routes use `AllowGuests` and the applicable gates. Preserve the guest policy and cluster prefix.
5. The remaining routes require admission and account checks. This group includes the home, OAuth consent, broadcast authorization, `authenticated_routes`, account pages, assistant, screens, activity, global search, pages and resources. Put tenant-owned pages inside tenant identification and the applicable subscription check. Keep the panel fallback inside the panel.

`admitted` places `auth_middleware` between authentication and the gates when configured. Otherwise `AccountGates` can admit the request itself through `Authenticate::admit` or `AllowGuests::admit`. The gates check verification, the second-factor challenge, required setup and recent password confirmation in that order. A redirect target must be reachable by a user who failed its check.

### Resource and page paths

Use named functions for handlers so `route:list` can identify them. A handler used for URL generation must identify a unique route. Specialize it by panel. For page route parameters use `Params<Segments<T>>` so the tenant segment stays out of the page's input.

- `AnyPanel::find` resolves the slug. `collection_routes`, `record_routes` and `record_page_routes` also register under a parent and key. Where the path has a record page's shape, share the router's parameter names. See `store_nested`. `Segments` reconstructs the nested slug. Resolve the parent in scope, authorize it and use `bind_parent` and `nested_parent` in `resource/parent.rs` to preserve it in generated links.
- Register a cluster's paths under its prefix with `InCluster`. A resource in that cluster must resolve only there. Keep export streams and action downloads behind `ValidateSignature`.
- An expanded row, View modal and action modal fetch uncached JSON from `expansion`, `record-view` and `action-modal` under the record. They still need the same access checks as the pages.
- A schema page registers its GET and header actions. A submit adds the PATCH and form endpoints. A custom page dispatches a named POST to a `PageHandler` after authorization, in the panel transaction. A dashboard registers filters and actions at its slug. The empty slug identifies the home.
- Put `HandlePrecognitiveRequests` on a save or action that validates as the user types. Laravel's route-level `.precognitive()` can answer before the write path performs its checks. `http/precognition.rs` consumes the header. Ask `request.is_attempting_precognition()` outside the middleware. Inside it, a handler reads `Precognition::current()` once into the `Write` or the `RunInput` it makes, as `Write::sent(kind, values, Precognition::current())` or `RunInput::sent(values, Precognition::current())`. The engine, the actions and a relation manager's generated link read only that value's check, and the door's checks make theirs with `Write::checking` and `RunInput::checking`. Share `precognition::throttle()` with live form state.

## Request context and jobs

Choose storage by lifetime. Put data needed only by this request in request extensions. A maintenance hold and a loaded tenant record belong there. Use `laravel::context::add_hidden` for values that downstream work needs, including the panel and URL, current tenant, locale, time zone, cluster, parent, write origin and the changes captured for undo. Laravel can propagate hidden context into jobs. Keep large objects and request-only handles out of it.

`RequestContext` calls the locale, remembered-login and appearance helpers before Inertia. A remember cookie may restore a user on a request that later fails CSRF. Record `LoggedIn` while that information is available. Read time through `i18n::timezone()` and the formatting locale through `i18n::formatting_locale()`. Check `Context::current()` in code that can run outside a request. Without a context there is no identified tenant and the default zone is UTC.

### Catalogs

Core ships English and Vietnamese. Change `packages/core/lang/en.json` and `packages/core/lang/vi.json` together, including accessible names and interpolation variables. CI copies both into `rust/halogen/resources/lang/` and `go/internal/lang/`. Rust embeds them in `i18n/mod.rs`. A panel can offer `vi` without providing a catalog. `Panel::translations` can override individual interface messages. The Forge keeps its overrides in `rust/examples/demo/resources/lang/overrides/`.

Keep an application's labels in its typed catalog. Register one with `Panel::catalog` and provide panel-specific messages with `catalog_translations`. The host covers every panel locale. A plugin supplies English and may fall back to it for an omitted locale. Check every supplied locale for missing keys at boot. Official plugins ship both complete catalogs.

Preserve a `Label` until the request resolves it. `AnyPanel::translating` scopes the panel's catalog translations to the task so `Label::text` and `Catalog::message` see them without putting catalogs in job payloads. Enter that scope for browser requests, the API, MCP calls and queued work. When spawning a task or returning a stream, use `i18n::carrying_translations` or `carrying_translations_through` to retain the caller's overrides.

### Crossing a queue

Capture `Workplace::current()` in a job payload. In `workplace.rs` it carries the panel name and URL, routing, tenant, origin and locale. A job executed by a test can start with a context of its own even when the production queue propagates the dispatcher's. Restore the workplace with `enter()` or use `authorize(&user)` to check admission and membership again. When borrowing a caller's context, `scope` restores it afterwards.

Keep short-lived data shared across requests in Laravel's cache, bound to the user and an expiry. Make a single-use operation depend on winning the removal. For example, the undo path proceeds only for the request whose `cache::forget` removed the entry.

## Inertia from a package

`HandleInertiaRequests` in `http/middleware/handle_inertia_requests.rs` implements the panel's `inertia::Middleware`. Check all five responsibilities when adding a page or a shared prop.

| Method       | What to preserve                                                                                                                                                                                                                                       |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `root_view`  | Render `rust/halogen/resources/views/app.html`. Put the import map and module preloads ahead of consumers, then fonts, stylesheets and nonced branding. Preload messages and the initial chunks before the app entry. Prefetch other pages afterwards. |
| `version`    | Use `AnyPanel::asset_version`. It folds the application, fonts, selected stylesheet or theme, loaded modules, presets and extra stylesheets into one hash. Falling back to the host's Vite hash would version the wrong assets.                        |
| `share`      | Runs before the route's own middleware, including on partial reloads. Delay tenant and handler-dependent work until the prop resolves.                                                                                                                 |
| `configure`  | Encrypt history unless the panel opts out with `without_history_encryption()`. Logout clears history. Disable the application's SSR gateway for panels that omit `Panel::ssr`.                                                                         |
| `error_page` | Use `Halogen/Error` for the panel's error response.                                                                                                                                                                                                    |

The initial shell reads navigation drawings from `iconNodes` and reserves space where the renderer supplies a drawing. The login shell can submit without waiting for the bundle. Omit the shell when `RootPage::ssr()` reports server markup. Call `.without_ssr()` on pages that must stay client-rendered, including guest, custom and error pages.

### Typed pages and props

Name the page in `halogen_schema::PageComponent`, describe its props in `halogen_schema::props` and `contract/v1/pages.schema.json` and add the renderer file under its declared `PAGES`. Preserve the typed shape of `panel` and `auth.user`. Send only the approved user fields through `schema::PanelUser`. `panel_access` shares the admission decision with authentication. The browser loads interface messages from `panel.catalogUrl`.

- Resource hooks supply the parts of `heading`. A record's title travels under `schema::RECORD_TITLE` (`$title`). Send breadcrumbs for record and relation pages. A crumb can keep its title when the user cannot open the URL.
- Include only reachable sub-navigation entries. Authorize again on the target route. Load `subNavigationBadges` separately after the page.
- Follow `contract/README.md` for icon-bearing props. `icon_nodes::of` extracts the named drawings and `icon_nodes::prop` defers their collection until requested. A prop loaded separately carries its own map. Limit `recordIconNodes` to the relevant dynamic columns and record action states.

### Compute only the requested props

Authorize the page in the handler on every request. Put expensive data behind `inertia::lazy`, `optional` or `defer` so a reload that asks for a notification count can skip the list and schema. In `record_modal_prop`, a simple resource uses a lazy prop when `?create=1` or `?edit={key}` opens the modal and an optional prop otherwise. Use the same pattern when a URL controls whether a prop belongs on the first response.

Distinguish reuse within one request from reuse by the browser.

- When several closures need the same result, use `http::memo::once` over `laravel::once_for`. Include everything that distinguishes results in the key. `once_borrowed` handles borrowed computation and leaves a failed lookup available for retry.
- Inertia once props let the browser retain navigation, the user menu and resource schemas between visits. Use a stable content hash across application instances. Keep records out of those props. `PageResponse` shares navigation after the route has established access and tenancy. Skip that work on a partial visit that leaves navigation alone.

### Schema answers and policy decisions

A schema must be reproducible from its declaration and answer. Resolve a request-dependent closure when collecting the answer. Running it while rendering the schema could send two different schemas under the same key.

1. In `ResourceSchema`, `table_answer` and `schema_answer` evaluate user and request decisions. `resource/answer.rs` defines `TableAnswer`, `SchemaAnswer` and `UserTable`. Share the resulting table across the list, counts, exports, actions and programs. Avoid a second column policy check when reading rows.
2. Build from those answers with `table_schema_for` and `schema_for`. Use `form_schema_for` with the resolved field access. If an input cannot be represented in the key, include the output it determines in the answer.
3. `PageAnswer` incorporates the page's form, infolist access and live settings. `PageAnswer::key` hashes the revision, the answer and the surroundings, including panel, locale, form defaults and content locales. `schema_prop` in `http/handlers/resources.rs` defers construction until the browser needs that key. Check two users and two locales as in `rust/examples/demo/tests/panel/schema_keys.rs`.

For decisions about a user alone, `http/user_decisions.rs` marks GET and HEAD with `user_decisions::enter`. `decided_once` distinguishes user, tenant, panel, resource or page and ability. Go through the policy or page authorization helper to share the result. A write can change a policy's answer during the request, so it asks each time.

For decisions about one record, see `resource/decisions.rs`. The generated check uses `decided` inside `reading(user, &record, future)`. The page's `Seen<PageReader>` retains the resulting `ReadRecord`. Pass that handle to other props and use `ReadRecord::reading` around their checks so they reuse decisions for that user and record. A write must find its own record and authorize it again under the applicable lock or version check.

### Toasts

Use `Notification::send()` for page feedback. In `notification/mod.rs` it accumulates toasts in hidden context and flashes the complete `toasts` array in order. Two hooks and a save can all contribute without overwriting each other. A background job has no Inertia flash. Use the appropriate delivery channel there.

A `NotificationAction` carries the toast's action. Keep the undo action's identifier `undo` across locales. Check `schema::Flash` for other response state, including `conflict` for an overtaken save.

## Requests and validation

Choose extraction by when authorization must run. A body consumer such as `Request`, `Valid<T>`, `ValidRequest<T>` or `Json<T>` goes last. Middleware that needs parsed input calls `load_input`. A handler that must refuse an unauthorized user before reporting invalid data takes `Request`, checks access and then calls `request.validate::<T>()`. Parse a credentials type with `Password` fields early so that failed validation cannot flash the password as old input.

- Use a Laravel `Ability` for synchronous or asynchronous policy functions. Await `check` and use `authorize()` to propagate the policy's message as a refusal or `allowed()` for a decision.
- Build dynamic `Rules` with `field` and use `sometimes` for a partial update. Validate the input map and attach additional failures to the appropriate field with `InvalidInput`. Propagate validation errors so an Inertia visit gets the error bag and JSON gets a 422 with `message` and `errors`.
- A middleware can get a path or domain parameter from `request.current_route()?.param(name)`. Use `form_urlencoded::parse` when the handler needs the raw query. For a database value give the target type explicitly, as in `let value: Value<'static> = x.into();`.
- A browser gate can send the user to a page that resolves the problem. Preserve the intended destination when appropriate. A JSON client needs the status and error body. Keep API problem responses in the API responder so router and middleware failures follow the same format.

## The toolbox, assistant and screens

Programs act as panel users. Keep each operation behind the resource's scope, policy and field access, even when a message or a saved screen supplies the arguments. The common protocols live in `docs/shared/ai-tools.md` and `docs/shared/assistant-protocol.md`.

### Toolbox

`ai/tools/` builds a `Toolbox` for the panel, user, credential grant and actions. Add a tool by describing its inputs and results, then call the panel operation through the existing reads, writes or actions. A tool-specific query could miss the resource scope, tenant or exposure.

`ai::can` in `ai/access.rs` checks the operation opened by `ResourceHooks::ai`, the grant and the applicable policy. Preserve the distinction between a correctable `ToolError` and information the caller must never discover. A closed resource and a record outside scope both look missing. Keep field paths on errors the caller can correct.

Ask for `Approval` after checking the operation. MCP uses `Confirmation` for irreversible work. The assistant uses `Answered` for every write and can offer an action's undo. A caller declining approval must leave the resource untouched.

### Assistant runs

Only the host enables `Panel::assistant`. Register the host's conversation models through `conversations::<C>()` and the `ConversationStore` derive. Share `panel.assistant` only where the user is admitted, within a tenant on a tenant panel and outside impersonation.

| Files under `assistant/`                   | Where to make a change                                                                                     |
| ------------------------------------------ | ---------------------------------------------------------------------------------------------------------- |
| `mod.rs`                                   | Admission, rate, daily token budget, step limit, retention, instructions and panel actions                 |
| `settings.rs`, `provider.rs`, `providers/` | `AI_PROVIDER`, provider selection, the step types and the adapter to Laravel's AI SDK                      |
| `conversation.rs`, `store.rs`              | The user's `Assisted` session, message checks, row persistence, sending, approving, following and stopping |
| `run.rs`, `steps.rs`, `calls.rs`           | Run lifecycle, history sent to the model, tool calls, proposals and approved work                          |
| `stream.rs`, `transcript.rs`               | UI message stream chunks and replay from the stored answer                                                 |

Keep the host's instructions after Halogen's. Build a stable tool list, starting with the reachable toolbox and screen composition. Offer `get-shared-context` only for shared context and `suggest-edits` for a shared form. The provider adapter can retry a transient failure before the first event, up to three attempts total. A retry after emitting output could duplicate a step.

`Run::start` dispatches background work under `Origin::Assistant`. The answer row records progress and a one-second heartbeat. Conditional writes stop a run that another server has stopped. The initiating request streams over a channel. A follower can reconnect on another server through `stream::follow`. A running answer silent for thirty seconds reads as interrupted. A concurrent message during a run gets 409.

A proposed write ends the step. Keep the frozen call, records and versions for the sixty-minute approval window. The approvals endpoint sends accepted calls through the toolbox again. A message sent while proposals wait declines them. See `http/routes/assistant.rs` for the session boundary. Conversation streams run without `WriteSession`, while a call's screen page ages the flash as a normal visit.

### Screens

`show-screen` composes tables, figures, charts, records, widgets and text. Persist the query with `screens::<S>()` and `ScreenStore`. Resolve it as the current viewer on each visit. Saving the author's results could expose records to a different viewer.

Use `screens/resolve.rs` for part queries, limits and `Faults` with paths the model can correct. Respect the contract's bounds on parts and figures, combine chart groups beyond the first 49 into Other and keep a table within its allowed page sizes. When the viewer of a saved screen lacks access to a part, show its unavailable state.

`http/handlers/screens.rs` checks ownership for edits. A copy starts private and unpinned. `screen_calls.rs` serves a screen from a conversation and `screen_parts.rs` serves saved part data. Keep pinned items under the Screens navigation entry. Use the test kit's `resolve_screen` for a query that needs neither a conversation nor a provider.

## Guest pages

Start with `auth/pages.rs` for `Login`, `RequestPasswordReset` and `ResetPassword`, and `auth/registration.rs` for `Registration`. Each declares typed input and builds a form from the supplied fields. Login and reset can check the request through `authenticate`. Registration supplies `register`. The panel retains routes specialized by page and panel, with paths drawn from `AuthSlugs`. Keep guest validation in `auth::validate`. A uniqueness rule on a form without a model table needs an explicit column through `unique_in`.

- In `http/handlers/auth.rs`, the login checks the credentials and panel admission before logging in. An enabled factor starts a pending challenge. Otherwise record the login, dispatch the security event and redirect to the intended destination with the dashboard as fallback.
- Count failures for both the normalized login on a network and the network as a whole. `auth::login_key` folds case and accents. A cache lock serializes the check, validation and failure count per network. For limits that charge every attempt, use `rate_limit::attempt`. Return throttling as a field error so the form stays usable.
- The password broker uses the email address even if the login uses another `LOGIN_FIELD`. In `http/handlers/password_resets.rs`, refuse a denied user inside the link callback so the broker can forget the token. Report delivery failures and keep the public reply uniform. Observe `Panel::timebox` for login and reset link requests.
- Check the events Laravel's guard already dispatches. Preserve exactly one attempt, failure, throttle or registration event as applicable. With `without_login()` the host handles login. Send an Inertia visit through a location response when leaving the panel for the host's page.

## Before you finish

- Check the host declaration, boot failure and request path together. Give each public item a doc comment and each invalid setting a useful diagnostic.
- Cover shared behavior in `conformance/http/` and Rust-specific behavior in The Forge or a package fixture. For record access, compare page, JSON, program and timeline results in `rust/examples/demo/tests/events/hidden_fields.rs`. Script assistant runs with `app.fake_assistant()`.
- Change the contract with any wire change. Keep generated artifacts owned by CI out of the diff. Follow `testing-halogen` and the maintainer's local limits for checks.
