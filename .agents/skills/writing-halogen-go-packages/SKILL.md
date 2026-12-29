---
name: writing-halogen-go-packages
description: Use when working on Halogen's Go module in go/, from Laravel package registration, sealed builders and field pointers to resource boot, page props, validation, actions and queued work. Covers accounts, tenancy, plugins, renderers, the HTTP API, both MCP servers, the assistant and the test kit. For application code in a host or an example, follow the Laravel Go skills.
---

# Write Halogen's Go packages

Start with a call a host can make in `halogenhq.dev/halogen`. Trace what its builder records, what the panel resolves at boot and what a request supplies. These have different lifetimes. A resource can have two registrations, two users can see different actions on one registration, and one request can check a form and then save it.

Work from `go/` unless a path starts at the repository root. Run `.agents/skills/writing-laravel-go-apps/scripts/docs-path.sh` there for the resolved framework's guides. Check its public source beside them and cite the file and line for the behaviour you depend on. Start with `packages.md` for registration, `routing.md` and `middleware.md` for requests, and `inertia.md`, `validation.md` and `database.md` for the page and its writes. The LG entries in `roadmap/upstream.md` record framework gaps.

| Read | Before you change |
|---|---|
| [Bindings](references/bindings.md) | A builder that takes a field pointer, or what a package accepts from another |
| [Registration](references/registration.md) | What boot resolves, a copy of a resource, or what a panel or a plugin registers |
| [Requests](references/requests.md) | A route, its guard, a session write or a login. It says who may reach each endpoint |
| [Pages](references/pages.md) | What a viewer reads, a policy decision, a schema's key, a prop, a label or an asset |
| [Writes](references/writes.md) | Validation, a hook's place, an upload, an action's run or a queued job |
| [Programs](references/programs.md) | The development server, MCP, the HTTP API, the assistant or a screen |

## Find the declaration and its callers

The module's root package assembles the panel. A host imports a builder from its area. A package under `internal/` lets several areas share an implementation without importing the root. Read its package comment before moving code there.

| Change                       | Follow it through                                                                                                                                                                                           |
| ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Panel configuration          | `panel.go` and `typed.go`, then `branding.go`, `sidebar.go`, `locale.go`, `icons.go`, `renderhook.go`, `panel_domain.go` or `panel_middleware.go`. Check the setting in `boot.go` and `plugin_settings.go`. |
| A request                    | `routes.go`, `stack.go`, `internal/panelsession` and `csp.go`. Follow shared data through `share.go`, `toasts.go` and `error_notifications.go`.                                                             |
| A sign-in or account setting | `accounts`, `auth_options.go`, `login.go`, `password_reset.go`, `email_verification.go`, `account_pages.go` and `internal/accountflows`                                                                     |
| A resource                   | `resource_contract.go`, `resource.go` and the relevant `resource_*.go`. For external data read `store_resource.go` and `store.go`.                                                                          |
| A viewer's access            | `schema_answer.go`, `user_decisions.go`, `record_decisions.go`, `projection.go` and `internal/wire`                                                                                                         |
| A resource page              | `pages.go`, `page_view.go`, `states.go`, `options.go` and `option_form.go`. For lists see `summaries.go`, `list_groups.go`, `lazy_tables.go`, `scroll.go`, `editable_columns.go` and `reorderings.go`.      |
| A write                      | `write.go`, `writes.go`, `internal/validate` and `precognition.go`. Check `extra_input.go`, `children.go`, `related_values.go`, `upload.go`, `softdeletes.go` and `events.go` for its effects.              |
| An action                    | `actions.go` for placement, `action_runs.go` and `selection.go` for requests, `run.go` for execution, `queued.go` and `resource_undo.go` for work after the response                                        |
| Related records              | `relation_manager.go` and `relation_pages.go` for managers, `resource_nested.go` for nested resources                                                                                                       |
| Other pages                  | `schema_page.go`, `record_page.go`, `custom_page.go`, `dashboard.go` and `cluster.go`                                                                                                                       |
| Tenancy or extensions        | `tenancy` and `tenancy*.go` for membership and scope. For extensions read `plugin*.go`, `assetmodules.go`, `renderer.go` and `custom_elements.go`.                                                          |

Look up fields and layouts in `form`, list controls in `table`, infolists in `entries`, actions in `action`, dashboards' contents in `widgets` and links in `navigation`. Keep the workbook implementations in `export/xlsx` and `imports/xlsx`. Importing `export` or `imports` alone should leave the workbook dependency out of a host's binary.

A feature that keeps rows in the host's database takes a store interface in the root package. Trace `activity_log.go` into `activitylog` or `discussion_routes.go` into `discussions`. Follow the same pattern for `collaboration`, `dashboardlayouts`, `databasenotifications` and `savedviews`. A host may implement any of these interfaces, so never add a method to a released one. Declare an interface of its own, assert the store to it and do without what a store lacks, as `answerColumnFinding` does with `HasAnswerColumns`.

For a command, start at `console.New[U]()`. The Go generators read `console/stubs` and the selected renderer's bundle supplies its own stubs. Keep the shared plugin repository files in `console/stubs/plugin` identical to the ones in `rust/halogen/src/console/stubs/plugin` at the repository root.

## Design the host's call

Use the [vocabulary and setter grammar](../halogen-components/references/vocabulary.md) to match the Rust implementation. Check how a host will write the whole declaration before choosing a signature.

- Return a pointer from a builder constructor such as `form.NewTextInput`. Chain setters on pointer receivers and take children together, as in `form.New(fields...)` and `halogen.NewRelationGroup(label, managers...)`. Keep options on the builder.
- A host can keep `panels := halogen.For[models.User]()` in its panel package (D77). Define constructors that need this user type on `Typed[U]` beside their result types. A caller can then write `panels.NewResource[models.Product]()` or `panels.NewDashboard[F](slug)`. When the ability already determines the user, keep a function such as `NewPanel(id, access)` or `NewPage[D](title, access)`.
- Let a method take the type its caller chooses. `Tenant[T]()` selects a tenant model, `Version[V](field func(p *M) *V)` infers a column type and `ModelLabel[T i18n.Words](label T)` accepts display text. A callback can return its concrete builder, as in `func(p *models.Product) *form.Form`.
- A fixed value or flag takes `X`. Disable a default with `WithoutX`. Avoid boolean switches. Use `XOn` for an operation, `XWhen` for an expression, `XFunc` for a server callback, `XFor` for an ability and `XFrom` for a container size.
- Start a callback that reads the request or does I/O with `ctx context.Context` and return an error. A formatter can read the record alone. `Scope` takes the query alone. `QueryFunc` takes the context, query and user, with a filter's value last, and returns the narrowed query and an error. `URLFunc` takes the context and the record. Name a lifecycle hook for its moment, as in `MutateBeforeSave`.
- Use `Slug` to set the slug and `Labels` to read the resource's names. Start predicates with `Is`, `Has`, `Can` or `Should`. Keep initialisms intact.
- Define an enum once in `schema` and prefix constants with its type, as in `schema.OperationEdit` and `schema.StatusSuccess` (D71). The generator behind `go generate ./schema` takes the contract's Lucide names and writes `schema.Icon` constants in `schema/icons.go`.
- For visible words, call `messages.WordsOf` in `internal/messages` and retain both results. Boot can use the text available there. A catalog key must survive until the request can resolve it in the viewer's locale.

### Keep type conversions at the boundary

Use the generic type for the host's declaration and a shared implementation for the work. This keeps each loop, query and boot check from compiling for every combination of models and users. Follow `Panel[U]` through `engine` to `panel`, `Resource[M, U]` to `resource` and `RelationManager[O, R, U]` to `relationManager`. Source tables, pages and dashboards follow the same pattern.

Wrap a host callback when the setter receives it. Store the wrapper on the engine and delegate reads to the engine. Make these conversions in one place even if the function will first run on a worker.

- An engine sees a record as `any` holding `*M` and a user as `auth.Authenticatable` holding `*U`. Reach model, query and user operations through `rows.Model`, `rows.Rows` and `users.Users`.
- Use `As`, `Held` and `HeldAll` from `internal/rows` or `internal/users`. Pass a pointer that might be nil through `Held`. An interface containing a typed nil would otherwise look like a record or a signed-in user.
- An omitted hook must stay nil so the engine can tell whether to run it. See `hookOver`, `readOver` and `valueOver` in `resource_hooks.go`. Give the field the wrapper's function type.
- When both types are available at the call, constrain them there. When two declarations meet at boot, compare their `reflect.Type` values. For instance, a navigation item can hold several callbacks without carrying `U`. Collect their user types in `users.Taken` and call `Check` against the panel's type. Name the item and panel in the error. Repeat the check for items constructed during a request, since `users.As` panics on a mismatch.

## Check the change

Use `testing-halogen` to select the suite. Leave builds and suites to CI (D72).

| Observable result                | Where to cover it                                                                                                                                                                                                                                                                                                       |
| -------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Wire data                        | Follow `contract/README.md`. Change `contract/v1` and its copies together. `halogentest` checks page props, partial reloads and JSON responses against the contract.                                                                                                                                           |
| Builder output                   | Declare each corpus file in `halogentest/parity`. Derive expectations from the contract. In `conformance/parity` record gaps with a phase in `known-missing.json` and intentional differences with a reason in `accepted.json`.                                                                                         |
| Behaviour every language shares  | Add a case under `conformance/http`. The Forge runs it through `HTTPCases.RunEach`. Each entry in the suite's `known-missing.json` must identify a case and phase. A listed case that passes fails the run.                                                                                                             |
| Application code                 | Use `halogentest` helpers such as `AssertPanelBoots`, `AssertResourceBoots`, `AssertResourceSmoke`, `AssertTenantIsolation`, `ReadList`, `ReadFormPage` and `ReadRelationManager`. Use `internal/testhook` for access beyond the public API. Ship assertions over Laravel's fakes for queued work and broadcasts (D35). |
| Invalid declarations             | Use a failing host fixture for compiler diagnostics. For boot errors configure an invalid panel alongside the package and assert the message. Use `halogentest.NewFixtureRenderer()` when the test draws no page.                                                                                                       |
| Assistant responses              | Script replies with `halogentest.FakeAssistant`, send messages and approve proposals with `NewAssistant` and check screens with `ResolveScreen`. In `conformance/assistant` use `streams` for events, `providers` for provider wires and `script.json` for The Forge.                                                   |
| Docs samples                     | `examples/shop/tests/scenes` compares Shop's declarations with `conformance/previews`. Keep the scenes frozen and trace a mismatch to its builder or a contract change.                                                                                                                                                 |

Match `gofmt` to `go.mod` for generic methods. Start the doc comment of a public package's exported name with that name. Match errors with `errors.Is` or `errors.AsType`. The module, the examples and the plugins share the root's `.golangci.yml`, which enables the standard linters, `errorlint` outside tests and `revive` in the public packages and the plugins.

Place a feature in The Forge where the magazine needs it. Update its row in the [coverage map](../../../examples/forge/coverage-map.md). Use Shop for guide samples. When a capability is missing, record a task in the owning phase before trying to demonstrate it.
