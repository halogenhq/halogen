# Package fixtures

`rust/halogen/tests/` holds what a panel does that The Forge has no honest place for. Each file is a target of its own, and each opens with a comment that says why it isn't in the demo.

## Support

The targets share `rust/halogen/tests/support/` with `pub mod support;`. The crate names no driver, so its dev-dependencies turn on PostgreSQL.

| File | What it gives |
|---|---|
| `mod.rs` | One `User`, with `EDITOR` (Ann, who may read everything) and `WRITER` (Bao, who may not), the panel ID `Write`, `create(panel)` and `configure(panel)` for an application, and `boot_report(&panel)`, the text of an expected boot failure |
| `tenants.rs` | The `Publication` tenant with `FORGE` and `ANVIL`, found by slug, and `PUBLISHER`, who belongs to both |
| `access_tokens.rs` | `AccessTokens`, an `AccessTokenStore` that keeps personal access tokens in memory, for the API's and MCP's tests |
| `renderer/` | `renderer::Fixture` over a static bundle, with a stale and an unversioned one for the boot's refusals |
| `elements/`, `openapi/`, `themes/` | The inputs of the tests that name them |

The session provider of these applications finds nobody, so a signed-in request goes through `acting_as`.

## Targets

| File | What it covers |
|---|---|
| `accounts.rs` | Accounts of users in memory who log in with a username: login limits, password reset by email, Laravel's events beside the panel's, remember cookies and each panel's social login callback |
| `action_transactions.rs` | An action that leaves the transaction of a panel whose writes run in one |
| `activity_log_tenants.rs` | Two panels that share a library, each with its own log, and an archive without one |
| `api_panels.rs` | An API without a UI, its problems, limits and boot refusals, and the OpenAPI 3.1 document |
| `authorize_with.rs` | `Panel::authorize_with` before a policy's check and a custom page's `authorize` |
| `billing.rs` | A subscribed and an unsubscribed tenant: redirects, toasts, `402`, exempt pages |
| `clusters.rs` | A custom page and a dashboard in a cluster |
| `console.rs` | The installer and the generators, run as an application does |
| `custom_page_actions.rs` | A custom page's typed header actions and a wizard step's validation |
| `dashboards.rs` | Another page as the home, and the dashboards that the boot refuses |
| `discussions_in_panels.rs` | A page's discussion in each panel and tenant |
| `error_messages.rs` | What a toast and the HTTP API tell a user of an error, on a store whose every write fails |
| `guest_access.rs` | What a guest may open, and what stays closed |
| `hidden_columns.rs` | What a save does with a field whose column the model doesn't serialize, on a page and in a repeater's items |
| `icon_sets.rs` | Icon sets: their order under the panel's own icons, their drawings in a response, and their refusals |
| `mcp_links.rs` | The link to the panel's page where the user of an AI client that takes no form confirms a run |
| `modal_forms.rs` | An action's modal fields, live and with options, asking at the action's own address wherever it stands |
| `nested_search.rs` | The global search of a nested resource, under a parent record that the user can't open |
| `page_activity.rs` | A schema page's saves in the activity log, and what each reader of the Activity page sees of them |
| `plugin_conformance.rs` | A plugin with a queued action, conforming on the test kit's panel with its `FixtureNotification`s |
| `plugin_providers.rs` | A second factor and a global search provider that a plugin supplies |
| `plugin_service_providers.rs` | The service providers that plugins bring, registered once whichever panels add them |
| `plugin_settings.rs` | A plugin's additions beside the host's settings, and their conflicts |
| `record_page_activity.rs` | A record page's save as one entry of the activity log, and what its reader sees, the record's title included |
| `related_fields.rs` | A related value that searches its options, behind the gates of a select's |
| `related_search.rs` | A list's search through a relation that reaches its records through others |
| `renderer.rs` | The renderer contract: the bundle and its compressed copies, the import map, the preloads, the prefetches and the boot's refusals |
| `resources_with.rs` | Actions and a column that a plugin adds to every resource |
| `schema_pages.rs` | The same schema pages in two panels |
| `secrets.rs` | A `Secret` that reaches no browser, activity log, MCP client or debug line |
| `server_rendering.rs` | `Panel::ssr` against a stand-in for Inertia's SSR server, and what `halogen:ssr` writes |
| `sessions.rs` | A panel's session under requests that overlap, and after it ends |
| `store_filter_options.rs` | A record store's select filter whose options each visit reads for the user |
| `store_resource_hooks.rs` | A store resource's hooks, pages under a record, writes and a plugin's placement in a cluster |
| `store_resources.rs` | A resource over an in-memory store, and what the boot refuses of one |
| `tenant_domain.rs` | A host per tenant |
| `tenant_isolation.rs` | The isolation kit, on a store that forgets the tenant |
| `themes.rs` | Theme presets: their files, their order and their refusals |
| `parity/`, `compiles/`, `ui.rs` with `ui/` | The builders' parity, and the programs that they accept and reject |

`rust/halogen-macros/tests/` has `input.rs` (an input's JSON Schema) and `rows.rs` (the columns that a page receives of a record, D11) beside its `compiles/`, and `ui.rs` with `ui/`.

Go's counterparts are `_test.go` files beside the package: the panel's in `go/`, a builder's in its area's package, and the kit's own in `go/halogentest`.

## Requests in a fixture

- A request picks its tenant with `app.halogen().tenant(&FORGE)` or an explicit URL, and the second panel with `panel::<Write>()` before the tenant.
- A fixture's row implements `HasKey` and `StoredRecords` itself. Halogen implements them for every `#[model]`.
- Carry the cookies through a redirect to a page of the panel before you check a toast.

## Extensions

An extension's crate tests without an application:

- `assert_plugin_conforms::<U, R>(plugin)` checks a plugin's value in a panel of its own, which shows the test kit's `FixtureNotification`s, as a queued action needs. `assert_plugin_conforms_in::<P, R, _, _>(panel)` checks `P` as `panel` adds it, in a panel of any ID and tenant.
- `plugin_app(base_path, panel)` with `FixtureUser` runs its feature tests on SQLite in memory, and migrates the table of `FixtureNotification`, which a test's panel with a queued action shows. They queue no run: a test of the run derives `DatabaseNotificationStore` over a model of its users. Keep them in a target that links nothing of an application: laravel-rust collects every `#[laravel::auth::page]` that a binary links, and refuses to start an application that routes none of them.
- `assert_theme_conforms::<T, R>()` checks a theme's files, contrast, tokens and selectors against the version of the theme contract that it declares. The Forge's is in `rust/examples/demo/themes/forge`.
- `assert_icon_set_conforms::<S>()` checks an icon set's rules, which the boot checks too, and that it gives every `IconAlias` an icon that it draws. A set's drawings join the process's, so a fixture set takes an ID that no other test's set has.
- `runPluginElements`, from `@halogenhq/conformance/plugin`, checks a plugin's custom elements in the browser's terms.
- Go has `halogentest.AssertPluginConforms`, `AssertThemeConforms` and `AssertIconSetConforms`. A Go test builds the panel itself, and gives one with a queued action `DatabaseNotifications(halogentest.FixtureNotifications())`, whose table `halogentest.FixtureMigrations` creates.
