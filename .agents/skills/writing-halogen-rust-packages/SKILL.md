---
name: writing-halogen-rust-packages
description: Use for Halogen's Rust packages and generated host code. Covers panel registration, plugins, model and store resources, related values, writes and actions, rendering, middleware, routes, jobs, Inertia, accounts, tokens, the API, MCP, assistant and saved screens. Includes references for tenants, billing, assets, commands and generators. Pair with halogen-components for builders or wire changes.
---

# Writing Halogen's packages for Laravel Rust

Follow a host declaration from the service provider to a request that uses it. Identify what the host decides when it builds the panel, what registration can check and what depends on the caller. For example, a plugin can add a column to several resources at boot. Each list still needs to decide whether this user can see the column or search its values in this tenant.

Work in `rust/`. Short source paths below start at `rust/halogen/src/`. The package implements the panel, `halogen-macros` generates code in the host crate, `halogen-schema` describes the wire types and `halogen-react` embeds a renderer.

| Task | Read |
|---|---|
| Change the middleware stack, a session write, maintenance, a route or a token's issuer | [HTTP](references/http.md). Read it before you add a route or a layer: it says which guard each group needs |
| Change a page's props, the schema's key, a policy decision, a job's context, a toast or a request's validation | [Pages](references/pages.md) |
| Change the resource engine, a related value or a record store | [Resources](references/resources.md) |
| Change a tool, MCP, the assistant or a screen | [Programs](references/programs.md) |
| Change the login, a password reset or registration | [Accounts](references/accounts.md) |
| Scope records to a tenant, serve a domain or check a subscription | [Tenants](references/tenants.md) |
| Change what a panel asks of its renderer | [Renderers](references/renderers.md) |
| Serve a theme, bundle or asset module and share imports | [Assets](references/assets.md) |
| Choose features, add commands or ship stubs and migrations | [Console](references/console.md) |
| Name a builder or change a resource across the wire | `halogen-components` |
| Change an npm package, its bundle or the copies | `halogen-frontend` |
| Choose fixtures, assertions and CI coverage | `testing-halogen` |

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

## A record as its reader sees it

The engine returns `Seen<R>` for one of two sealed readers. It bundles a `ReadRecord`, visible values and the parts specific to that reader. Fix a missing restriction where the engine selects those values. Every handler that consumes the same read should get the same protection.

1. **Compute exclusions.** In `resource/unseen.rs`, `Unseen` can omit a whole field or parts of its items, a block type or a related record. Keep the stronger exclusion when combining rules. `leave_out_of` covers names derived from a withheld attribute or relation, including `meta.seo`, `user__name` and `comments_count`. Include nested fields in `FieldAccess::unseen`. Use `EditForm::related_access` to narrow access by related policies. Preserve column positions in table access for the schema key.
2. **Build a page read.** `ResourceReads::view_record` and `edit_record` return `Seen<PageReader>`. In `resource/declared/reads.rs`, use a View infolist's projected values, access and lazy section keys when present. For a form prefer the record's own form, which may be locked or narrowed. Otherwise resolve form access for the member or guest. `Seen::page` applies the exclusions. Resolve a resource form separately if the schema needs it.
3. **Share the result.** Follow Edit, View, View JSON and simple resource modals through `http/handlers/resources.rs`. Check relation manager modals, option editing and collaboration's open check too. Use one owner for the heading, sub-navigation, relation managers, timeline, discussion and AI access. Send `values()` or `take_values()`. Serializing the model directly would bypass the reader.
4. **Answer a program.** In `records/mod.rs`, start with the View values. Use `uncomputed` to protect excluded fields in computed output. A host representation goes through `Unseen::of` and the record's form access. Apply exposure exclusions with `Seen::program`. The internal `answer` takes only `Seen<ProgramReader>`. The host receives `RecordValues` with the key, title, attributes, version and related records. Keep both invalid reader substitutions in `rust/halogen/tests/ui/record_of_another_reader.rs`.

List rows stay in `IndexRecords` with the user's table and the columns withheld by `Narrowing`. The activity log may have only stored changes, so use `Unseen` directly. For values outside a page projection, compare the visible form, tables including lenses, expansions and infolist with their declarations. A masked display in one place must never restore a name another place withholds.

## Types and traits that a host uses

- Put `#[non_exhaustive]` on a public struct with public fields and on a public enum, unless it is complete by nature, as `SortDirection` is. The code that the macros generate compiles in the host's crate, so it can't write such a struct field by field either.
- Give a struct that a host builds a `new` with the required values and a setter for each other one, as `NewActivity` has. For a row that a store returns, `new` alone is enough. The store sets the other fields.
- Give a method that a trait of `halogen::store` gains a default body. Hosts implement these traits.
- Bound an extension trait of `halogen::testing` by `sealed::Sealed`. List each event that the panel dispatches in `testing/events.rs`, so that a test can build it with `fixture`.

## Before you finish

- Trace the host declaration, boot diagnostics and request together. Document public items and give an actionable remedy for each rejected setting.
- Add shared HTTP behavior to `conformance/http/`. Cover Rust-specific behavior in The Forge or a package fixture. Compare page, JSON, program and timeline access in `rust/examples/demo/tests/events/hidden_fields.rs`. Script assistant responses with `app.fake_assistant()`. For token changes check `conformance/http/security/tokens-belong-to-their-panel.json` and the panel-specific refusal tests.
- Update the contract for wire changes. Leave CI's generated copies out of the diff. Follow `testing-halogen` for local checks and leave the suites to CI (D72).
