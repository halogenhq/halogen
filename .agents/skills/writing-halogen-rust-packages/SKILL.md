---
name: writing-halogen-rust-packages
description: Use for Halogen's Rust packages and generated host code. Covers panel registration, plugins, model and store resources, related values, writes and actions, rendering, middleware, routes, jobs, Inertia, accounts, tokens, the API, MCP, assistant and saved screens. Includes references for tenants, billing, assets, commands and generators. Pair with halogen-components for builders or wire changes.
---

# Writing Halogen's packages for Laravel Rust

Follow a host declaration from the service provider to a request that uses it. Identify what the host decides when it builds the panel, what registration can check and what depends on the caller. For example, a plugin can add a column to several resources at boot. Each list still needs to decide whether this user can see the column or search its values in this tenant.

Work in `rust/`. Short source paths below start at `rust/halogen/src/`. The package implements the panel, `halogen-macros` generates code in the host crate, `halogen-schema` describes the wire types and `halogen-react` embeds a renderer.

| Task                                                              | Start with                       |
| ----------------------------------------------------------------- | -------------------------------- |
| Scope records to a tenant, serve a domain or check a subscription | [Tenants](references/tenants.md) |
| Serve a theme, bundle or asset module and share imports           | [Assets](references/assets.md)   |
| Choose features, add commands or ship stubs and migrations        | [Console](references/console.md) |
| Name a builder or change a resource across the wire               | `halogen-components`             |
| Change an npm package, its bundle or the copies                   | `halogen-frontend`               |
| Choose fixtures, assertions and CI coverage                       | `testing-halogen`                |
| Compare the Go implementation                                     | `writing-halogen-go-packages`    |

## Package boundaries

Resolve framework questions against `rust/Cargo.lock`. The workspace requires `laravel-rust` 0.7 from crates.io. In `rust/`, locate the resolved version's guides with `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`. Read `packages.md` and `container.md` for a provider. For a page, follow `routing.md`, `middleware.md`, `requests.md` and `inertia.md`. For work that outlives the response, check `events.md`, `context.md` and `queues.md`. Verify the public signatures in the source beside the guides and cite the file and line.

- Use the library path `laravel`, including in expansions that call `laravel::embed!`. Leave the framework's `#[doc(hidden)]` items and names starting with two underscores alone. Look for a public trait or a documented convention first. Examples include `HasKey::KEY_COLUMN` for a model's key and `url.intended` for a return visit.
- Keep `ai` and `database` on the package's normal framework dependency. The host chooses the database driver. A standalone CI job that needs a driver can select `--features laravel-rust/database-postgres`. Check optional dependencies against `rust/deny.toml` and the feature list in [Console](references/console.md).
- Keep renderer dependencies and UI framework names within the boundaries in `AGENTS.md`, comments, tests and stubs included. Depend on `Renderer` inside the panel.
- Use `model_column.rs` for common column, key and relation operations. Put connection lookup, transactions and driver-specific text or JSON operations in `model_database.rs`. Generate code where the host's concrete types are needed. Follow `#[halogen::resource]` through `rust/halogen-macros/src/resource/`, especially `engine.rs`, `query.rs`, `saving.rs`, `writes.rs` and `tenancy.rs`. Expose the package operations those expansions need through `halogen::macro_support`.

## The panel's provider

A `Panel<U, I>` implements `ServiceProvider`. The user satisfies `PanelUser` through `Authenticatable + Serialize`. The second parameter implements `PanelId` and defaults to `Admin` with ID `admin`. Put a choice like `.id::<Write>()` immediately after construction. A page, login page, plugin or boot callback bound to a different ID can prevent the panel from booting.

Carry the ID through the handler's `Inject<Panel<U, I>>` and its middleware. Two panels can use the same user type and register the same operation at different URLs. For code that only reads configuration, dereference the panel to `AnyPanel<U>`. Pass an `Arc<AnyPanel<U>>` into a lazy prop or a relation tab. Cloning the panel shares the configuration until a builder changes it.

Locate the state in `panel/mod.rs` and the shared operations in `panel/any_panel.rs`. Group a setter with its callers in `panel/auth.rs`, `panel/http.rs`, `panel/pages.rs`, `panel/locale.rs` or `panel/ai.rs`. Trace the result through four points in `panel/provider.rs`.

1. **Provider discovery** starts in `providers`. Add `SharedServiceProvider` and call `plugins_providers`. Laravel registers the shared provider once. It discovers configuration, commands and listeners, adds `Prune`, mounts the `halogen` view namespace and binds `Panels` and the assistant's `Answering`. A host can register `HalogenServiceProvider<R>` for the installer and generators before declaring any panel.
2. **Registration** records the plugin providers in `app.builder::<PluginProviders>()`. In `register`, apply `with_plugins(Some(app.config()))` and default the brand to the application name. Bind the selected renderer, the configured panel and `CurrentPasswordCheck`. Register the notification store and the broadcast and activity listeners where enabled.
3. **Routing** waits for `check()` to succeed. Return early on failure so route collisions can't hide the boot diagnostics. Install the API problem responder, register assets and public files and include the configured WebSocket origin in the routed panel's policy. Mount with `app.routing().routes(...)`. Track shared renderer namespaces and public URLs in `app.builder::<RoutedFiles>()` so each application in a test process registers its own routes once.
4. **Boot** resolves the registered panel and attempts to mount it in `Panels`. Run `check_with_plugins` against the resolved configuration. In `boot.rs`, `check_with` collects builder problems and checks each concern, including disks and public files. Report the owner, setting and fix together. Once the checks and mount succeed, await each plugin's `boot`, then the host's `on_boot` callbacks. Return errors to Laravel.

### Panel identity and registration

Check `panel/mounted.rs` for the registry's keys. IDs must be distinct for a user type and paths distinct on a domain. Panels storing database notifications must agree on the notification model. Commands including `halogen:doctor`, `halogen:prune` and `halogen:openapi` use the registry, as does discussion delivery.

Read the active panel through `panel::current::<U>()` inside the package. Hosts use `halogen::panel::<U>()` and `halogen::is_panel::<Write>()`. Hidden context carries the panel name. Without it, lookup falls back to the first registration for that user type. Carry the intended identity explicitly across a queue or into another panel.

- Register a default declaration with `resource::<R>()`. Use `configured_resource(value)` to register variants under different slugs. Resolve requests by slug so the type can occur more than once.
- Give a page its panel-specific `PageOptions` via `page_with` or `custom_page_with`. The first member to call `join_cluster` brings in the cluster's page.
- Expect the host's session guard to recognize a user who signed in through another panel. Authorize admission on each panel.
- Use discovery for tagged listeners and commands. For an event that must be observed during the transaction, follow the `#[listener(at_dispatch)]` examples in `action/undo.rs`.

### Plugins and resource additions

Start at `Plugin<U, I>` in `plugin.rs`. Its `Config` determines what the plugin registers. Discovery sees the sections' defaults and registration sees the resolved sections. If a setting can install another plugin, make its providers available during discovery. `PluginProviders::problems` checks agreement between the passes. Record exclusive settings with `BootChecks::sets` to catch conflicting declarations from the host and plugins.

In `panel/http.rs`, `with_plugins` processes the queue until it has registered even the plugins added by other plugins. Then `Panel::resources_with` callbacks see the complete set of registrations. Inspect the `ResourceIdentity` and return the accumulated `ResourceAdditions` unchanged when skipping a resource.

Follow the additions from `resource/additions.rs` through `ResourceCapabilities::add`. Each `DeclaredResource` keeps its `added` actions and columns alongside the `filtered` tables. Carry both through lenses and nested registrations. Check `resource/declared/added.rs` for effects on the schema answer, row states, header, modal and bulk authorization. Dispatch an added panel action by key through `ResourceIdentity`. Keep typed record actions on their own path. Stores accept added actions and columns and reject an added `PanelFilter` at boot. See `rust/halogen/tests/resources_with.rs`.

## The resource engine

Choose the public operation first. For metadata a host uses `Resource::identity()`. To act for a user, open `panel.records(&user, slug).await?`. The resulting `UserRecords` offers `list`, `read`, `create`, `update`, `delete` and `run`. Trace the API and AI tools through these operations. Use the same public calls in host examples.

Start at the re-exports and `BoxFuture` in `resource/mod.rs`. The following paths are relative to that module.

| Concern                          | Files                                                                                                                                                   |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Capabilities and implementations | `capabilities.rs`, `declared/identity.rs`, `declared/access.rs`, `declared/schema.rs`, `declared/reads.rs`, `declared/writes.rs`, `declared/actions.rs` |
| Typed declarations and abilities | `declared/parts.rs`, `declared/typed.rs`, `declared/policy.rs`, `model_resource.rs`, `box_ability.rs`                                                   |
| Registration and URLs            | `configuration.rs`, `labels.rs`, `headers.rs`, `parent.rs`, `keys.rs`                                                                                   |
| Lists, scope and choices         | `table_query.rs`, `narrowing.rs`, `options.rs`, `lens.rs`                                                                                               |
| Record visibility                | `projection.rs`, `results.rs`, `seen.rs`, `unseen.rs`                                                                                                   |
| Persistence and replacements     | `write.rs`, `replaced.rs`, `engine/writes.rs`, `engine/related_values.rs`, `engine/deletes.rs`, `engine/record_files.rs`                                |

A model and a store each provide a `DeclaredResource`. Its `ResourceParts` hold the declaration and its `TypedResource` connects the concrete types. Work through `ResourceEngine` and `RecordSource`. Prefer `RecordFacts` for operations every record supports. Ask for `ModelFacts` when you need a model's foreign keys, soft deletes, translations or touch. Check an optional capability before using it.

**A plugin can let the host choose the model.** Follow `rust/halogen-macros/tests/compiles/generic_over_the_model.rs`. The resource declares `model = L` on `impl<U: LabelUser, L: LabelModel> halogen::ResourceHooks for LabelResource<U, L>`. Put the model parameter after the user. The plugin's trait exposes typed column constants such as `L::NAME`, plus `query` and `delete`. A type parameter has no generated setter for each column. Require both `create_record` and `save_record` and implement them through the trait. Each returns the model.

In the macro's `resource/generics.rs`, `check_generic` rejects `version`, `soft_deletes` and `parent` for a generic model. Resources generic over the user also omit `import` and `export` because the queue restores jobs by concrete type. Generate only the parameters each item uses. Keep the facts separate for each model with `facts_of` in `resource/engine/facts.rs`.

**Route every related value through the engine's `RelatedValue`.** In `resource/engine/writes.rs`, `EditForm::related_values` collects the links of a belongs-to-many field, repeater items and layout records, a manager's join row and plugin values. Follow `links.rs`, `children.rs`, `join_rows.rs` and `plugin_values.rs` beside it. The last adapts the public `form::RelatedValue<M>` to the engine trait in `related_values.rs`.

- Implement loading and locking, access, validation and version handling on the value. Check whether changing it alone moves the version column. Include what the page must hash through `versioned`. Preserve item keys for matching rows and detect changes to the rows the user edited.
- `TakenValues::take` separates related input before the resource hooks run. Write a belongs-to layout first so its key can go on the owner. Write the remaining values after the owner's row in the same transaction. Return the field changes for events. Keep replication, options and boot problems on the trait too.
- Use `ImportColumn::related_value("topics")` to name a form field stored outside the model's columns. The plugin opts in with `IMPORTS` and decodes the cell in `form::RelatedValue::import`. Boot rejects a mapping to a value that can't import. Use `ImportColumn::relationship` for a foreign key resolved by a related title.

### A resource over a record store

Start at `StoreParts::with` in `store/declaration.rs` for defaults, actions and configuration checks. Follow `StoreTyped<R>` in `store/typed.rs` for the typed operations. The generated policy denies guests. Keep behavior that models and stores share in the engine.

- Use `StoreEngine` and `StoreSource` in `store/engine.rs` for single keys, batches, pages with or without totals, matching keys and counts. Resolve selections through the source. A store has no SQL connection. Aggregates return 422. Refuse atomic bulk runs and write previews that require transactions.
- Wrap the store's operations with `StoreHooks` in `StoreSave` and `StoreDelete`. Preserve Precognition on saves. A simple resource can replace the modal save with `EditAction::save_with`. Reject that setting at boot when the action opens an edit page.
- Get the version through `RecordVersions`, backed by `RecordStore::version`. Pass it to `RecordSave::update`. Map `Stored::Stale` to `Saved::Stale`, report the conflict and discard files staged by the losing write. Verify the form field changes on create, update and delete events in `rust/halogen/tests/store_resource_hooks.rs`.

### A record as its reader sees it

The engine returns `Seen<R>` for one of two sealed readers. It bundles a `ReadRecord`, visible values and the parts specific to that reader. Fix a missing restriction where the engine selects those values. Every handler that consumes the same read should get the same protection.

1. **Compute exclusions.** In `resource/unseen.rs`, `Unseen` can omit a whole field or parts of its items, a block type or a related record. Keep the stronger exclusion when combining rules. `leave_out_of` covers names derived from a withheld attribute or relation, including `meta.seo`, `user__name` and `comments_count`. Include nested fields in `FieldAccess::unseen`. Use `EditForm::related_access` to narrow access by related policies. Preserve column positions in table access for the schema key.
2. **Build a page read.** `ResourceReads::view_record` and `edit_record` return `Seen<PageReader>`. In `resource/declared/reads.rs`, use a View infolist's projected values, access and lazy section keys when present. For a form prefer the record's own form, which may be locked or narrowed. Otherwise resolve form access for the member or guest. `Seen::page` applies the exclusions. Resolve a resource form separately if the schema needs it.
3. **Share the result.** Follow Edit, View, View JSON and simple resource modals through `http/handlers/resources.rs`. Check relation manager modals, option editing and collaboration's open check too. Use one owner for the heading, sub-navigation, relation managers, timeline, discussion and AI access. Send `values()` or `take_values()`. Serializing the model directly would bypass the reader.
4. **Answer a program.** In `records/mod.rs`, start with the View values. Use `uncomputed` to protect excluded fields in computed output. A host representation goes through `Unseen::of` and the record's form access. Apply exposure exclusions with `Seen::program`. The internal `answer` takes only `Seen<ProgramReader>`. The host receives `RecordValues` with the key, title, attributes, version and related records. Keep both invalid reader substitutions in `rust/halogen/tests/ui/record_of_another_reader.rs`.

List rows stay in `IndexRecords` with the user's table and the columns withheld by `Narrowing`. The activity log may have only stored changes, so use `Unseen` directly. For values outside a page projection, compare the visible form, tables including lenses, expansions and infolist with their declarations. A masked display in one place must never restore a name another place withholds.

## Renderers

Follow the host's `.renderer::<React>()` from `halogen::Renderer` to the `PanelRenderer` in `renderer.rs`. A panel serving pages needs a renderer with a valid ID, all required assets and the same schema version as the panel. Check a change to that contract against the implementation in `rust/halogen-react/src/lib.rs`.

| Constants               | What to verify                                                                                                                  |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `ID`, `PATH`            | The asset target is `react`, the namespace is `halogen-react` and the generated Rust path is `halogen_react::React`.            |
| `PACKAGE`, `STYLESHEET` | Installation selects `@halogenhq/react` and a generated theme imports `@halogenhq/react/app.css`.                               |
| `ASSETS`, `DIST`        | Embed `dist` with `laravel::embed!` and keep the directory available for debug reads.                                           |
| `SHARED_MODULES`        | Give each shared specifier a runtime entry. The import map must resolve it to the same instance for host modules and the panel. |
| `PAGES`, `EXTENSION`    | A page such as `Halogen/Resources/Index` resolves to `src/pages/Resources/Index.tsx` in the manifest.                           |
| `STUBS`                 | Each generator can look up its stub by name and read the embedded source.                                                       |
| `SCREEN`                | The document has an empty `<script type="application/json"></script>` for the panel's words. Without one, no `show-screen`.     |

Check for `app.js`, `app.css`, `fonts.css`, `manifest.json`, `version.json` and each shared entry in the browser bundle. Compare the `schema` in `version.json` with `schema::VERSION`. Server rendering also needs `Renderer::SSR`, which `halogen-react` has behind its `ssr` feature. Panels using one renderer share its bundle route.

For an unexpected request on first paint, trace `PanelRenderer::chunks`. Follow static imports from the app and the opening page for preloads. A host page and `Halogen/Error` add no page chunk. Prefetch other panel pages, skipping guest pages, consent and errors. Read the manifest afresh in debug builds so local bundle changes reach the browser.

Keep default features off on the renderer crate's dependency on `halogen`. Edit the bundle sources and stubs in `packages/react`. CI copies them into the crate. In `rust/halogen-react/tests/conforms.rs`, check the stub copies and `assert_renderer_conforms::<React>()`. That assertion covers boot, page entries, shared modules, stubs and the package stylesheet. For a package test without a real bundle, use `rust/halogen/tests/support/renderer/`.

## The middleware stack

Register through `app.routing().routes(...)`. Putting the panel inside the host's web group can run Inertia twice. Two version checks against different assets produce a 409 on every visit. Trace `mount` in `http/routes/mod.rs` in request order. Look for the layers under `http/middleware/`.

| Layer                                                            | Work on the request or response                                                                                                                      |
| ---------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `compression()`                                                  | Compress eligible responses. Leave streamed CSV and compressed fonts alone.                                                                          |
| `csp::SendContentSecurityPolicy`                                 | Issue a request nonce. Include the policy on maintenance pages, expired requests and lock timeouts.                                                  |
| `EncryptCookies::except`                                         | Keep the theme, scheme and sidebar cookies readable by the browser.                                                                                  |
| `PreventRequestsDuringMaintenance`                               | Mark a request for maintenance before loading its user.                                                                                              |
| `WriteSession`, `ReadSession`, `StartSession`                    | Choose the write and lock behavior before Laravel loads the session.                                                                                 |
| `SessionLoaded`, `SessionEnded`                                  | Resolve the user, return a read to `ReadSession`, preserve flash on prefetch and catch an expired login before Inertia or CSRF can replace the page. |
| `RequestContext`                                                 | Choose panel, locale and appearance and record a remembered login.                                                                                   |
| `inertia::middleware(HandleInertiaRequests::new(panel.clone()))` | Set up the root view, asset version and shared props.                                                                                                |
| `PageResponse`                                                   | Handle held requests, run the forgery check and share navigation on the way out.                                                                     |
| `Panel::middleware`                                              | Run middleware supplied by the host within the panel's protections.                                                                                  |
| `LimitUploads::megabytes(2)`                                     | Limit ordinary multipart bodies. Imports and uploads set their own limits.                                                                           |

Place a layer that can end a request inside the policy layer so its response gets the header too. Laravel's `Next::run` returns a rendered response even when a downstream handler fails. Use `authenticate::rendered` to preserve that behavior when composing checks.

Watch the debug stack budget in `rust/halogen/tests/stack.rs`. Group checks that have the same position and exemptions, as `RequestContext`, `PageResponse` and `AccountGates` do. Build their futures in separate calls to `macro_support::boxed`. Keep a layer separate when a route needs to remove it independently, as with `WriteSession`.

### Session writes and concurrent requests

Decide whether a route writes the session before the handler runs. Laravel writes the whole session back. A background read that writes a stale snapshot can overwrite a concurrent save and extend the lifetime of an idle session.

- For JSON lookups, staged uploads and broadcast authorization, follow `.without_middleware::<WriteSession>()`. In `read_session.rs`, Precognition and an Inertia partial GET without `X-Halogen-Save-Session` also skip the write. A user-driven filter visit can request a save. A full visit normally writes and ages the flash.
- A read-only request sees neither flash nor errors. It sends back neither the session cookie nor `XSRF-TOKEN`. A write fails in tests and debug mode. Guard shared middleware with `halogen::is_session_read_only`. Check that polling can't keep the user signed in.
- In `block_session.rs`, `BlockSession` serializes writers with a cache lock keyed by the hashed session ID. The cookie driver skips locking. Both `session_lock` and `session_lock_wait` default to ten seconds. A host can opt out with `without_session_lock`. Preserve the 423 response with `Retry-After: 1` on timeout.
- When the user is gone, `SessionEnded` returns 401 for JSON requests, Inertia writes and read-only Inertia visits so the renderer can keep unsaved input. Remove that middleware on guest routes. Follow `intended.rs` when a gate must remember a URL or flash a toast during a read-only visit. The Inertia location response starts a full visit that can write.

### Maintenance

Follow the marker set by `halogen:down` into `maintenance.rs`. The early check accepts the bypass at `GET {panel}/{secret}` and issues a twelve-hour cookie. Changing the secret invalidates the cookie. Use `request_user` before `PageResponse`, including in Inertia's `share`. A held request must avoid a user lookup while the database is being migrated.

The later check can serve `Halogen/Error` with status 503 or a JSON response. Preserve the configured `Retry-After` and `Refresh` headers. Program endpoints and the readiness probe use `ReportMaintenance` without the browser bypass.

## Routes

Choose a group in `http/routes/mod.rs` by the state the handler needs and who may call it. Register fixed segments before parameters. Add each reserved name to the applicable list in `PANEL_SEGMENTS`, `RECORD_SEGMENTS` or `TENANT_ROOT_SEGMENTS`. Check what remains available when a host omits the UI.

### Outside the browser stack

| Setting                                   | Routes                                                                                                              |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `Panel::mcp`                              | MCP POST and protected resource metadata under `/.well-known/oauth-protected-resource`, including the tenant routes |
| `Panel::oauth`                            | Authorization server metadata, token exchange, revocation and optional client registration                          |
| `Panel::api`                              | The API and OpenAPI document in `api/routes.rs`, including tenant paths                                             |
| `Panel::readiness_route`                  | The availability probe at `GET {panel}/ready`                                                                       |
| UI catalogs                               | `GET {panel}/lang/{locale}.js` including the content hash in the query, also on tenant domains                      |
| `content_security_policy_report_to_panel` | Reports at `POST {panel}/csp-reports` without cookies or CSRF tokens                                                |

Apply body limits and throttles to these endpoints directly. `without_ui()` returns after the program endpoints and the probe, before catalogs, reports and browser routes. Keep OAuth consent in the authenticated browser group.

**Personal access tokens belong to the issuing panel.** Use `AnyPanel::channel_path` for the stored identity, such as `/admin` or `staff.example.com/admin`. In `ai/tokens.rs`, pass the panel first to `AccessTokens::create`, `tokens`, `revoke` and `authenticate`. Creation reads the panel's token settings. Keep the actor and token owner distinct during revocation.

- Follow `docs/prologue/upgrade/0-5.md#token-panel` to assign tokens to the panel that issued them. A custom `AccessTokenStore` saves `AccessTokenRow.panel` and returns it in `PersonalAccessToken`. Scope `tokens(user, panel)` and `revoke(user, panel, id)` to the owner and panel. Treat another panel's token as missing. Compare the queries in `rust/halogen-macros/src/access_token.rs` with the model and migration stubs.
- `find(id)` loads the credential. Verify the secret and active state, then compare the issuer before touching last use. Preserve both levels of `laravel::Result<Result<(U, PersonalAccessToken), TokenRefusal>>`. Another issuer gives `TokenRefusal::Invalid`, an empty issuer `TokenRefusal::WithoutPanel`. Both get 401. Only the latter explains in `error_description` that the user must replace the token. Check `ai/resource_server.rs` and `api/auth.rs` together.
- Keep the tenant out of the issuer key. Check membership and the grant on each call. A personal token can reach the owner's present and future memberships unless restricted by `Grant::only_tenants`. On a tenant panel, route MCP calls through the tenant URL shown when issuing a token. In `enter_tenant`, an authenticated call at the panel URL gets 403. A tenant outside membership or grant gets 404. Keep each URL's metadata consistent with the URL the client called.

### Inside the browser stack

Use the brand for the group's head, with the title template `%s · Brand` and robots set to `noindex, nofollow`. Keep each remedy reachable by a user who failed its gate.

1. Guests can reach the manifest, locale switch and `Panel::routes`. The host's routes keep the application's upload limit. Use `RedirectIfAuthenticated` for login, registration, password resets and social login. The old address's revert link works with or without a login. A pending login can reach its second-factor challenge.
2. Require admission for logout, verification and stopping impersonation. Leave out the later account gates on these routes. Logout also omits `SessionEnded`.
3. Group password confirmation with factor management. Use `AccountGates::without_set_up` so the user can configure a required factor. Check recent confirmation again for sensitive changes.
4. If the host enables `guest_access()`, put readable resource routes behind `AllowGuests` and the applicable gates. Keep the guest policy and cluster prefix.
5. Protect the remaining routes with admission and account checks. These include home, OAuth consent, broadcast authorization, `authenticated_routes`, account pages, the assistant, screens, activity, global search, pages and resources. Identify the tenant before serving its pages. Apply subscription checks where required and leave the account routes reachable. Keep the fallback within the panel.

When configured, `admitted` runs `auth_middleware` between authentication and the gates. Otherwise `AccountGates` can admit the caller through `Authenticate::admit` or `AllowGuests::admit`. Preserve the order of email verification, second-factor challenge, required setup and recent password confirmation.

### Resource and page paths

Name handlers so `route:list` can identify them. A handler used to generate URLs needs a unique route. Specialize it by panel. Extract page parameters as `Params<Segments<T>>` to keep the tenant segment out of the page input.

- Resolve a slug with `AnyPanel::find`. Follow `collection_routes`, `record_routes` and `record_page_routes` under a parent and key too. Reuse route parameter names when a nested path has the shape of a record page. See `store_nested` and the slug that `Segments` reconstructs. Resolve and authorize the scoped parent. Use `bind_parent` and `nested_parent` in `resource/parent.rs` to retain it in links.
- Register each cluster under its prefix with `InCluster`. Limit its resources to that prefix. Protect export streams and action downloads with `ValidateSignature`.
- Apply page access checks to the uncached JSON for expanded rows, View modals and action modals at `expansion`, `record-view` and `action-modal` under the record.
- Register a schema page's GET and header actions. Add PATCH and the form endpoints for a submit. A named POST to a custom page reaches its `PageHandler` after authorization in the panel transaction. Mount dashboard filters and actions at the dashboard slug. The empty slug represents home.
- Put `HandlePrecognitiveRequests` on saves and actions that validate as the user types. Laravel's route-level `.precognitive()` can answer before the write path checks access. In `http/precognition.rs`, the middleware consumes the header. Use `request.is_attempting_precognition()` outside it and take the check inside the handler as described under [Requests and validation](#requests-and-validation). Share `precognition::throttle()` with live form state.

## Request context and jobs

Pick storage according to how long the value must live. Put the maintenance hold and a loaded tenant record in request extensions. Use `laravel::context::add_hidden` for values that downstream work needs, including the panel name and URL, tenant identity, locale, time zone, cluster, parent, write origin and changes captured for undo. Laravel can carry hidden context into jobs. Keep request handles and large objects out of those payloads.

In `RequestContext`, set the locale, handle a remembered login and resolve appearance before Inertia. A remember cookie can restore a user even on a request that later fails CSRF. Record `LoggedIn` while that information is available. Read the zone from `i18n::timezone()` and the formatting locale from `i18n::formatting_locale()`. Check `Context::current()` when a caller might run outside a request. Without a context the zone defaults to UTC and there is no identified tenant.

### Catalogs

Change `packages/core/lang/en.json` and `packages/core/lang/vi.json` together. Include accessible names and check the interpolation variables in both locales. CI copies the catalogs to `rust/halogen/resources/lang/` and `go/internal/lang/`. See `i18n/mod.rs` for the Rust embeds. A host can offer `vi` directly and override individual messages with `Panel::translations`. The Forge's overrides live in `rust/examples/demo/resources/lang/overrides/`.

An application's and a plugin's own words are translated by Laravel's `lang/<locale>.json` files, by their English text. A plugin registers its directory with `app.translations(laravel::embed!("lang"))` in its service provider. Official plugins ship `lang/vi.json`.

Retain each `Label` until the request resolves it. Enter `AnyPanel::translating` for browser requests, API and MCP calls and queued jobs. This task scope lets `Label::text` use the active overrides without copying catalogs into jobs. It also sets the framework's locale, so `lang::get!`, a mail and a dispatched job follow the panel. Carry the translations into a spawned future with `i18n::carrying_translations` and through a stream with `i18n::carrying_translations_through`.

### Crossing a queue

Capture `Workplace::current()` in the payload. See `workplace.rs` for the panel name, URL, routing, tenant, origin and locale. Even when the queue propagates context in production, a test can execute a job with a context of its own. Restore the workplace with `enter()`. Use `authorize(&user)` when the work requires admission and membership to be checked again. Wrap work in `scope` when it must restore the caller's context afterwards.

For short-lived state shared across requests, bind a Laravel cache entry to the user and an expiry. Make a single-use operation conditional on winning the removal. The undo path proceeds only for the caller whose `cache::forget` removed the entry.

## Inertia from a package

Read the panel's implementation of `inertia::Middleware` in `http/middleware/handle_inertia_requests.rs`. Trace a page or shared prop through the five methods of `HandleInertiaRequests`.

| Method       | Responsibility                                                                                                                                                                                                                                               |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `root_view`  | Render `rust/halogen/resources/views/app.html`. Place the import map and module preloads before their consumers, then fonts, stylesheets and nonced branding. Preload the messages and opening chunks before the app entry. Prefetch other pages afterwards. |
| `version`    | Use `AnyPanel::asset_version`. Include the app, fonts, selected stylesheet or theme, modules, presets and extra stylesheets. The host's Vite hash describes different assets.                                                                                |
| `share`      | Expect this to run before route middleware, even on partial reloads. Delay work that needs a tenant or the handler's result until the prop resolves.                                                                                                         |
| `configure`  | Encrypt history unless the host calls `without_history_encryption()`. Clear history on logout. Disable the host's SSR gateway unless the panel selects `Panel::ssr`.                                                                                         |
| `error_page` | Render panel failures with `Halogen/Error`.                                                                                                                                                                                                                  |

Let the initial shell read navigation drawings from `iconNodes` and reserve space for drawings the renderer supplies. Keep the login form usable while the bundle loads. Skip the shell when `RootPage::ssr()` indicates server markup. Use `.without_ssr()` for pages that must render in the browser, including guest, custom and error pages.

### Typed pages and props

Declare the name in `halogen_schema::PageComponent`, the props in `halogen_schema::props` and `contract/v1/pages.schema.json`, and the renderer file under `PAGES`. Preserve the typed `panel` and `auth.user` props. Use `schema::PanelUser` to select the allowed user fields. Share the admission decision with authentication through `panel_access`. The browser fetches its interface messages from `panel.catalogUrl`.

- Assemble `heading` from resource hooks. Use `schema::RECORD_TITLE` (`$title`) for the record title. Send breadcrumbs on record and relation pages. Keep a crumb's title without its URL when the user can't open it.
- Limit sub-navigation to reachable entries and authorize the target on its own route. Load `subNavigationBadges` after the page in a separate request.
- Follow `contract/README.md` for props that name icons. Collect drawings with `icon_nodes::of` and defer that work with `icon_nodes::prop`. Give independently loaded props their own drawings. Limit `recordIconNodes` to the dynamic columns and record action states involved.

### Compute only the requested props

Authorize the page on every visit. Put costly work behind `inertia::lazy`, `optional` or `defer`. A partial reload for a notification count should be able to skip the list query and schema. Follow `record_modal_prop` for a simple resource. With `?create=1` or `?edit={key}` the modal belongs on the initial page and uses a lazy prop. Otherwise make it optional.

Choose where a result can be reused.

- Within a request, use `http::memo::once` over `laravel::once_for`. Include each input that changes the result in the key. Use `once_borrowed` for borrowed computations that should allow another attempt after a failed lookup.
- Between visits, Inertia once props let the browser retain navigation, the user menu and resource schemas. Use content hashes that agree across application instances. Keep record data out of these props. Let `PageResponse` share navigation once the route establishes access and tenancy. Skip the work on a partial visit that doesn't need navigation.

### Schema answers and policy decisions

The same declaration and answer must always produce the same schema. Evaluate a request-dependent closure while collecting the answer. Calling it later during construction could put two schemas under one key.

1. Use `ResourceSchema::table_answer` and `schema_answer` for user and request decisions. Follow `TableAnswer`, `SchemaAnswer` and `UserTable` in `resource/answer.rs`. Reuse that table for rows, counts, exports, actions and programs. Reading rows shouldn't repeat the column policy checks.
2. Construct the table and resource with `table_schema_for` and `schema_for`. Pass resolved field access into `form_schema_for`. When a closure's input can't go into the key, include the output it determines in the answer.
3. Include the page's form, infolist access and live settings in `PageAnswer`. Its `key` hashes the revision, surroundings and answer. Account for panel, locale, form defaults and content locales. In `http/handlers/resources.rs`, `schema_prop` defers construction until the browser needs the result. Compare two users and two locales as in `rust/examples/demo/tests/panel/schema_keys.rs`.

For user decisions, `http/user_decisions.rs` marks GET and HEAD through `user_decisions::enter`. Use the policy and page authorization helpers so `decided_once` can distinguish user, tenant, panel, resource or page and ability. A write can change the decision during the request. Ask again on each write.

For record decisions, follow `resource/decisions.rs`. Generated checks use `decided` within `reading(user, &record, future)`. Pass the `ReadRecord` retained by `Seen<PageReader>` to the other props. Wrap their checks in `ReadRecord::reading` to reuse decisions for the same record and user. Find and authorize the record again for a write, under the applicable lock or version check.

### Toasts

Call `Notification::send()` for feedback on a page. In `notification/mod.rs`, accumulate the toasts in hidden context and flash the whole `toasts` array in order. Check that feedback from two hooks and a save can arrive together. Use a delivery channel available to the recipient for a background job, which has no Inertia flash.

Use `NotificationAction` for the action on a toast. Preserve its identifier `undo` across locales. Check `schema::Flash` for other response state such as `conflict` after a stale save.

## Requests and validation

Choose extraction according to when access must be checked. Put a body consumer such as `Request`, `Valid<T>`, `ValidRequest<T>` or `Json<T>` last. Middleware can call `load_input` for parsed values. When a refusal must precede validation, take `Request`, authorize the caller and then call `request.validate::<T>()`. Parse credentials with `Password` fields early to keep passwords out of flashed input.

**Keep the check with the submission.** Read `Precognition::current()` in the handler. A single request can lead to several operations, each with its own input and check. The engine and generated code must never infer the check from the surrounding request.

- Use `Write::sent(kind, values, check)` for a save. In `resource/write.rs`, `WriteKind` distinguishes the whole form, section, cell, program, undo, import and replica. Carry the version when supplied. Follow `http/handlers/pages.rs` and `registrations.rs` for forms outside a resource.
- Use `RunInput::sent(values, check)` for an action. Keep the modal values and optional check together through validation, preparation and execution. In `action/run.rs`, `RunInput::new(values)` runs normally. Programs can request whole-input checks with `RunInput::checking(values)` and `Write::checking(kind, values, version)`. Check `records/mod.rs` for callers that validate before confirmation.
- Pass `&RunInput` to a relation manager's `BoundRelation::link` and generated `join_values`. Match the signature in `relation_manager/nested.rs` too. Follow `rust/halogen-macros/src/relation_manager.rs` into `validate_join_row` in `resource/engine/managers.rs`. It builds a form write with the same values and check, so a field check returns only the requested errors. When `input.is_check()`, verify the linkable keys and authorize the records. Call `input.stop_check()?` before any link changes. A successful check answers 204.

Use a Laravel `Ability` for synchronous or asynchronous policy functions. Await `check` and propagate the refusal with `authorize()` or read the decision with `allowed()`. Build dynamic `Rules` with `field`, use `sometimes` for a partial update and attach additional failures by field with `InvalidInput`. Return validation errors through Laravel so Inertia receives the error bag and JSON clients get 422 with `message` and `errors`.

Use `request.current_route()?.param(name)` for a path or domain parameter in an optional lookup and `form_urlencoded::parse` for the raw query. Give a database conversion its target, as in `let value: Value<'static> = x.into();`. Preserve the intended destination across a browser gate. For JSON, keep the status and error body. Route API problems through the API responder so router and middleware failures have the same shape.

## The toolbox, assistant and screens

Apply the user's resource scope, policies and field access to every tool call, including calls with arguments from saved queries or messages. Check the tools against `docs/ai-and-api/mcp-server.md#ai-tools` and the assistant's stream against `docs/shared/assistant-protocol.md`.

### Toolbox

Follow the `Toolbox` in `ai/tools/` from the panel, user, grant and actions to the underlying operation. Describe the tool's input and result. Reuse the existing reads, writes and actions so the tool respects the same tenant and record scopes.

In `ai/access.rs`, `ai::can` checks what `ResourceHooks::ai` exposes, the credential grant and the applicable policy. Keep field paths in a correctable `ToolError`. A closed resource and a record outside the scope both look missing. Exclude withheld data from searches, summaries and shared forms too.

Ask for `Approval` after checking access. MCP uses `Confirmation` for irreversible operations. The assistant uses `Answered` for every write and can offer undo when an action supports it. Declining must leave the resource unchanged.

### Screens in an AI client

The panel's MCP server offers `show-screen` to a client that declares MCP Apps. In `mcp/server.rs`, `draws` reads the declaration of a `2026-07-28` request, or the `Mcp-Session-Id` that `initialize` gave to an older client. The ID opens nothing that a client couldn't declare, so nothing signs or stores it. Tell no other client about resources or the extension.

`screens/card.rs` resolves the parts and `records/card.rs` builds each part's data. Send only what a program reads. Where the resource withholds a field, leave out what the host's functions compute of a record, since they may read it. `mcp/screens.rs` builds the document once for each locale, with the words and the registered colors in it and nobody's data. Its address holds the hash of all three.

### Assistant runs

Reserve `Panel::assistant` for the host. Register the conversation models with `conversations::<C>()` and the `ConversationStore` derive. Share `panel.assistant` only with an admitted user who has a provider, outside impersonation and within a tenant when required.

| Files in `assistant/`                      | Responsibilities                                                                     |
| ------------------------------------------ | ------------------------------------------------------------------------------------ |
| `mod.rs`                                   | Admission, rate, daily budget, step limit, retention, instructions and panel actions |
| `settings.rs`, `provider.rs`, `providers/` | `AI_PROVIDER`, provider selection, step types and the three providers' wires         |
| `conversation.rs`, `store.rs`              | `Assisted`, message checks, persistence, sending, approval, following and stopping   |
| `run.rs`, `steps.rs`, `calls.rs`           | Background work, model history, tools, proposals and approved calls                  |
| `stream.rs`, `transcript.rs`               | UI message chunks and replay from the stored answer                                  |

Append host instructions after Halogen's. Keep tool order stable. Start with the reachable toolbox and screen composition. Include `get-shared-context` only for shared context and `suggest-edits` for a shared form. Retry transient provider failures only before the first event, with three attempts in total. Redact known keys in provider errors and keep gateway credentials out of settings diagnostics.

Start background work with `Run::start` under `Origin::Assistant`. Save progress and a one-second heartbeat on the answer row. Use conditional writes so a stop from another server takes effect. Stream to the initial caller over a channel and allow reconnection through `stream::follow`. Treat a running answer silent for over thirty seconds as interrupted. A competing message during a run gets 409.

End a step that proposes writes with the frozen calls, target records and versions. Allow an hour to answer. Resume only the same waiting round, once, through the store's conditional `resume`. A competing request that lost the round gets 409. Recheck approved calls through the toolbox. Sending a message instead declines pending proposals. In `http/routes/assistant.rs`, omit `WriteSession` on conversation streams and age the flash normally on a call's screen page.

### Screens

Use `screens::place` for both conversations and screens. Include the panel's domain and path and the current tenant key. Keep an owner's conversations private. When pruning, exclude panels mounted at nested paths and their tenants.

The `show-screen` tool composes tables, figures, charts, records, widgets and text. Register persistence with `screens::<S>()` and `ScreenStore`. Encrypt the title and queries with the application key. Resolve the queries for each viewer. A shared screen must never reuse the author's results for another user.

Follow `screens/resolve.rs` for part queries, limits and `Faults` with paths the model can correct. Observe the contract's bounds on parts and figures. Group chart results beyond the first 49 into Other. Limit tables to allowed page sizes. Show an unavailable part when the viewer lacks access.

Check ownership in `http/handlers/screens.rs` and sharing permission for changes the team will see. A copy starts private and unpinned. Use `screen_calls.rs` for a conversation's screen and `screen_parts.rs` for a saved part's data. Group pinned entries under Screens. Exercise a query without a provider or conversation through `resolve_screen` in the test kit.

## Guest pages

In `accounts/pages.rs`, follow `Login`, `RequestPasswordReset` and `ResetPassword`. For `Registration`, see `accounts/registration.rs`. Each page declares typed input and builds its form from the supplied fields. Use `authenticate` for request checks on login and reset, and `register` for registration. Specialize routes by page and panel with paths from `AuthRoutes`. Keep validation in `accounts::validate`. Supply an explicit column through `unique_in` for uniqueness on a form without a model table.

- Check credentials and panel admission in `http/handlers/auth.rs` before logging in. Start a pending challenge for a user with an enabled factor. Otherwise record the login, dispatch the security event and redirect to the intended destination or the dashboard.
- Count failures for the normalized login on a network and for the whole network. `accounts::login_key` folds case and accents. Serialize the check, validation and failure count with a cache lock per network. Use `rate_limit::attempt` when every attempt counts. Return throttling as a field error.
- Use email for the password broker even when `LOGIN_FIELD` differs. In `http/handlers/password_resets.rs`, refuse a denied user inside the link callback so the broker can forget the token. Report delivery failures and keep the public reply uniform. Respect `Panel::timebox` on login and reset link requests.
- Check which events the guard dispatches. Emit each applicable attempt, failure, throttle and registration event once. With `without_login()`, leave sign-in to the host. Use an Inertia location response when sending a visit out of the panel to the host's login page.

## Types and traits that a host uses

- Put `#[non_exhaustive]` on a public struct with public fields and on a public enum, unless it is complete by nature, as `SortDirection` is. The code that the macros generate compiles in the host's crate, so it can't write such a struct field by field either.
- Give a struct that a host builds a `new` with the required values and a setter for each other one, as `NewActivity` has. For a row that a store returns, `new` alone is enough. The store sets the other fields.
- Give a method that a trait of `halogen::store` gains a default body. Hosts implement these traits.
- Bound an extension trait of `halogen::testing` by `sealed::Sealed`. List each event that the panel dispatches in `testing/events.rs`, so that a test can build it with `fixture`.

## Before you finish

- Trace the host declaration, boot diagnostics and request together. Document public items and give an actionable remedy for each rejected setting.
- Add shared HTTP behavior to `conformance/http/`. Cover Rust-specific behavior in The Forge or a package fixture. Compare page, JSON, program and timeline access in `rust/examples/demo/tests/events/hidden_fields.rs`. Script assistant responses with `app.fake_assistant()`. For token changes check `conformance/http/security/tokens-belong-to-their-panel.json` and the panel-specific refusal tests.
- Update the contract for wire changes. Leave CI's generated copies out of the diff. Follow `testing-halogen` and the maintainer's limits for local checks.
