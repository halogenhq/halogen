---
name: writing-halogen-go-packages
description: Use when working on Halogen's Go module in go/, from Laravel package registration, sealed builders and field pointers to resource boot, page props, validation, actions and queued work. Covers accounts, tenancy, plugins, renderers, the HTTP API, both MCP servers, the assistant and the test kit. For application code in a host or an example, follow the Laravel Go skills.
---

# Write Halogen's Go packages

Start with a call a host can make in `halogenhq.dev/halogen`. Trace what its builder records, what the panel resolves at boot and what a request supplies. These have different lifetimes. A resource can have two registrations, two users can see different actions on one registration, and one request can check a form and then save it.

Work from `go/` unless a path starts at the repository root. Run `.agents/skills/writing-laravel-go-apps/scripts/docs-path.sh` there for the resolved framework's guides. Check its public source beside them and cite the file and line for the behaviour you depend on. Start with `packages.md` for registration, `routing.md` and `middleware.md` for requests, and `inertia.md`, `validation.md` and `database.md` for the page and its writes. The LG entries in `roadmap/upstream.md` record framework gaps. See `roadmap/spike/s6-go-edition.md` for the Go implementation's design.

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
- Start a callback that reads the request or does I/O with `ctx context.Context` and return an error. A formatter can read the record alone. `Scope` takes the query alone. `QueryFunc` takes the context, query and user, with a filter's value last, and returns the narrowed query and an error. `URLFunc` takes the context and the record. `go/setters_test.go` checks these shapes. Name a lifecycle hook for its moment, as in `MutateBeforeSave`.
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

## Bind a builder

A form, table or infolist callback takes a pointer to a zero value of the model, its probe. In `form.NewTextInput(&p.Name)` the compiler checks that the field exists and its type fits. At boot `bind.Probe.Resolve` matches its address and type to a field of that exact probe. `db.Fields` supplies Laravel's column metadata, including the model's `db` tags. A pointer into a second product can pass the compiler and fail this check.

`bind.NewProbe` also allocates the record of each relationship to one, a single level deep, so a model that relates to itself ends. `Probe.Related` splits `&p.Category.Name` into the pointer to the relationship and the column. Resolve a relationship's title with `bind.ColumnIn(*relation, title)` in the constructor. For a relationship to several, take a function and read it with `bind.RelatedBy` or `bind.RelatedAllBy`, and `Check` its model once the relationship resolves. Call a host's declaration through `bind.Declared`, which turns a pointer through a record that the probe doesn't hold into a problem with its file and line.

Carry the probe with the fields that came from it. A repeater item, a block and a modal each need a probe for their own input type. `bind.ProbeOf(record)` works on a populated model, and `bind.ProbeOfNew(record)` prepares a zero one. For `form.FormData`, `Get` and `Set` use `ResolveWriteOnly` to reach a column missing from the record's JSON. For a related value with a JSON name and no column, use `ResolveRelated`.

### Sealed bindings

A builder supplies a **binding**. The package that accepts it requires a **binder**. Define both in `internal/bind/bindings.go` so the signature can mention internal types that a host can't import. A host can't implement that signature independently. Each package embeds its side under an unexported alias to keep the plumbing out of the host's API documentation.

Follow a table from the constructor to the resource.

1. `bind.TableBinder` requires `BindTable(probe *Probe, title string) (Table, error)`. The function type `bind.TableBinding` takes the same arguments. Its method calls the function. Reuse the pair across builders that produce the same kind of value.
2. In `table/table.go` declare `type tableBinding = bind.TableBinding` and embed `tableBinding` in `Table`. Implement `(*Table).bindTable`. In `table.New` allocate the builder, assign `t.tableBinding = t.bindTable` and return `t`. The method value captures the same pointer the setters receive. Initialize it on every construction path.
3. In `resource.go` use `type tableBinder = bind.TableBinder` and embed `tableBinder` in `TableSchema`. Constrain the callback result with `Resource.Table[T TableSchema]`. A host can return `*table.Table`. In `tableOver` call the promoted `BindTable(probe, title)` on that result and return any error to boot.
4. Cover a rejected host implementation in `testdata/hostbinders/main.go`. In `resource_contract_test.go`, `TestAHostsOwnTypeIsNoBuilder` checks for the wrong signature of `BindTable` and the missing `BindAction`. Match each intended diagnostic so an unrelated compiler error can't pass the test.

Find similar constraints where the builder is accepted.

| Receiver                                | Look for                                                                                                                            |
| --------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| Resource, transfer or dashboard         | `FormSchema`, `TableSchema`, `ImportSchema`, `ExportSchema` and `WidgetItem`. The `widgetBinder` alias refers to `bind.WidgetItem`. |
| Program access and server configuration | `AIAccess`, `APIAccess`, `APIServer`, `MCPServer` and `AssistantSettings`                                                           |
| Action placements and content           | `action.Item`, `form.Action`, `form.RecordHeaderAction` and `action.InfolistSchema`                                                 |
| Actions on the signed-in user           | `halogen.PanelAction`, `accounts.PanelAction` and `navigation.PanelAction` share `bind.PanelActionBinder`.                          |
| Navigation destinations                 | `navigation.Resource`, `navigation.Page`, `navigation.Cluster` and `navigation.Parent`                                              |

Navigation bindings can point straight at data. Use `bind.NavigationItemOf`, `bind.MenuItemOf` and `bind.NavigationItemsOf` for the item, menu item and grouped items. This avoids allocating a method value per binding whenever `NavigationFunc` runs. The target bindings in `resource_contract.go` carry the resource or page that belongs to the panel.

Use a concrete type if the host has a single choice. `accounts.NewRegistration` takes a callback returning `*form.Form`. `assistant.Assistant.Widgets` takes `...*widgets.Item`. Keep the accounts' shared bindings in `internal/accountsession`. Check an optional pointer before calling a promoted method. `Panel.Registration` accepts nil, while a typed nil from a resource's `AI` or `API` callback needs a boot error.

Pass the information the next package needs through the binding. `form.FormData` embeds an alias of `bind.FormData`. The form supplies `runState` to `BindFormAction` via `bind.FormActionBinder[*form.State]`. Entries call `Binds` through their embedded `form.Entry`. An infolist calls `form.New(i.components...).BindInfolistLayout` for the layout. The callback passed to `action.Definition.Content` can return any builder that satisfies `action.InfolistSchema`.

## Resolve the registration at boot

`Panel.Resources` takes `PanelResource[U]`. In `resource_contract.go`, `declared()` identifies the declaration and `panelResource(*Panel[U]) *resource` returns its engine. The private method makes the panel's user type part of the constraint. A resource for another user fails to compile. `PanelPage` and `DashboardPage` also use `declared()` and embed the bindings for navigation.

Build a model resource through `Typed[U].NewResource[M]()`. For data outside a model's table, pass a `TableSource` and a key function to `NewStoreResource`. Add capabilities as the store supports them, such as `StoreFinder`, `StoreCreator`, `StoreUpdater`, `StoreDeleter` and `StoreVersioner`. Reject a registration that offers a page its store can't serve.

### Declaration and resolution

Keep the host's settings on `resource` in `resource.go`. Put what boot derives from them in `resolution`. Read it through `r.resolved`. To decide where a field belongs, consider a clone whose host changes its form before registering it.

| Setting                                    | What boot produces                                                                             |
| ------------------------------------------ | ---------------------------------------------------------------------------------------------- |
| Model, title, version, ownership and rules | Key and route key columns, title column, version and owner fields and column rules             |
| Form and infolist callbacks                | Inputs, adjustments, disabled state, step hooks and entries                                    |
| `r.table`                                  | The bound table in `r.resolved.list` and its index columns                                     |
| `r.actions`, a `placedActions`             | The `boundActions` in `r.resolved.actions`. Read `bound` by place and `form` for form actions. |
| Access, transfers, lenses and selects      | Exposures, exporter, importer, lens lists and the related resources for option creation        |

Keep the policy, lifecycle hooks and original callbacks intact. In `placedActions`, `declared` holds items by place and `set` records which places the host configured. An explicitly empty list can suppress defaults.

`boot` caches both `booted` and `bootErr` on the resolution. `bootProblems` binds the declaration. When it succeeds, `bootLenses` builds the other lists. The panel checks relationships across the resources that booted and prepares the select forms. Read `r.resolved.stepHooks` when validating a step. Use `r.resolved.declared` for the resulting `schema.Resource` and `r.resolved.revision` for its schema key. Keep every viewer's decisions out of this shared state.

### Copies of a resource

Choose the copy by whether it will boot.

- **Another registration.** `Resource.Clone` copies the engine, records the original through `registered()`, assigns `clone.resolved = resolution{}` and clips the managers and rules slices. Apply the clone's settings before its own boot. `StoreResource.Clone` delegates to the same operation. A derived field in `resolution` starts empty even when the source has booted.
- **A relation manager's boot.** In `relationManager.boot` take the related resource's policy, query and ownership settings. Copy only `parentKeys` from its resolution into `inner.resolved`. Bind the manager's own form and list.
- **A request under a parent.** Retain the booted resolution. `resource_nested.go` adjusts navigation on the copy. `relationManager.bind` attaches an owner to a manager's copy.
- **A select's create form.** In `option_form.go`, `creatingWith` starts with the related resource's resolution. Replace the inputs, adjustments, disabled state, step hooks, form actions and form schema. Compute the revision again.

When adding derived data, review each place that specializes a booted copy. A form's own setting can change what another field in the resolution means.

### Panel registration

A host puts `console.New[models.User]()` and its panels in `laravel.Options.Packages`. The access argument of `halogen.NewPanel("admin", policies.ViewPanel)` returns an ability. Laravel may call `Register` several times, including during migration discovery. Each call must produce the same configuration.

`Panel.Check` and `Register` both run `check`. Registration claims the panel ID and mount, registers icons, AI settings and packages, installs plugins and checks the disks. For a panel with pages it also registers assets, listeners, views, middleware, routes and scheduled work. `WithoutUI` takes the `registerWithoutUI` path for the readiness probe, MCP and HTTP API routes.

- Use `app.Packages` for the renderer and stores implementing `laravel.Package`. Laravel registers an added package type once and honours an explicit application registration. Store panel-specific settings on the panel.
- Get the application's `registry.Panels` from `registry.For(app)` at registration and `registry.From(ctx)` in handlers, commands and jobs. Several applications can share one test process. Keep mounts, stores and plugin installations out of package variables.
- `Panels.Keep` compares stores of a type by value and reports both owners on disagreement. `Panels.Install` accepts a plugin ID once. The plugin's `Install` can register packages on the registrar it receives.
- A single-value setter calls `p.engine.checks.sets("X")` to detect a plugin overwriting another choice. Reserve settings that relax protections or send application data elsewhere for the host with `hostOnly`. See `Assistant`.
- Save setter errors with `p.engine.checks.problem`. Join them and binding failures with `errors.Join`. Name the panel and offending declaration and give a concrete fix, such as `Delete: policies.DeletePost`. Skip checks that require a failed resource to have booted.
- Check list access, usually `ViewAny`, and the model policy's `Create`, `Update` and `Delete`. `View` can fall back to `Update`. Require `Reorder` for a reorderable list. An omitted ability must never grant access.
- Follow `required_columns.go` for creates. Account for defaults and columns filled on create. Exclude pointers, the key, `created_at`, `updated_at` and fields tagged `db:",default"`.

## Route a request

Use `app.Bare` for the panel's routes (LG1). A host can have Inertia on its web group. Two Inertia middlewares would compare each visit against two asset versions, which can produce a loop of 409 responses.

`app.Middleware` gives the panel a pointer to the application's configuration. Wait for the router to ask for routes before reading `p.web.Web`. At that point the host has finished configuring cookie exceptions, session storage and CSRF protection.

Read `stack.go` from the outside in when deciding where a request can stop.

1. Wrap the response in `internal/compression` and set `Content-Security-Policy` inside it. Documents, JSON and SVG can use gzip. Skip streams of events, raster images, fonts and CSV downloads.
2. Take `EncryptCookies` and `StartSession` from the host. Add the panel's plain cookies to the exceptions. Put `panelsession.Write` ahead of `panelsession.Start` so writers acquire the session lock before loading data (D38).
3. Restore the user with the host's remember settings. Run `panelsession.Loaded` and `panelsession.Ended` before Inertia and CSRF. An expired session can then produce a 401 for a JSON request, Inertia write or read-only visit. This lets the browser keep an unsaved form.
4. Resolve the locale. For a returning user admitted through a remember cookie, `recordRememberedLogin` dispatches `LoggedIn`. `caughtTenant` recovers the tenant segment when needed. Pass the view, shared props, version, error page and history settings to `inertia.Middleware`.
5. `rootView` supplies the panel on the request context. Collect toasts, enter the account scope and run the host's `ValidateCSRFToken` inside Inertia so an expired page can return with a toast. Run middleware added through `Panel.Middleware` last.

### Guards and session writes

In `routes.go` pick the guard by who can reach the endpoint. Use `open` for login, reset, the second-factor challenge and other guest routes. It skips `panelsession.Ended`. A list with `GuestAccess` still passes the `Opens` check. Distinguish a signed-in user from a member who passed panel access, any required second factor and email verification. `authorizeAccess` shares the decision for that user within the request.

Mount tenant resources and pages inside tenant identification. Name resource routes `halogen.<panel>.<slug>.<verb>` with `Prefix` and `Name`. Use `routeParams` for tenant parameters and put reads of a record under its key. Follow the option form routes when a literal segment would compete with `{record}/{child}`. Restrict the parameter with `routing.In`. Call `pg.resolve(r)` in shared handlers to resolve a nested resource under its parent.

Use `reading(route)` for JSON reads, uploads, broadcast channel authorization and conversation streams. A read can overlap a write. It leaves flash, toasts and the session expiry alone. A mutation during a read fails in tests and debug mode. In middleware shared by both kinds of request, check `halogen.IsSessionReadOnly` before writing.

Precognition and partial reloads normally only read the session. A user-driven filter visit can send `X-Halogen-Save-Session` to persist a change. Full visits age the flash. Use `precognitive(route)` for a panel endpoint that offers validation as the user types. The throttle allows 60 checks per minute. An unsupported route rejects a precognitive request with 400. A host registers its own validating routes with Laravel's `Precognitive`.

### Account flows

Expose account settings, user interfaces and events through `accounts`. Start with `accounts.NewRegistration`, `accounts.NewMultiFactorAuthentication` or `accounts.NewProvider`. Implement the flows in `internal/accountflows`. Share their session data with `halogentest` through `internal/accountsession`.

Constrain the user type when the caller chooses a feature. `Panel.SocialLogin` takes providers and requires `*U` to implement `accounts.HasSocialLogin[U]`. A missing `FindForSocialLogin` fails at compile time. Pass the panel's callback through the client in `social.Options` on both redirect and return. Two panels can use the same provider.

Check panel access and second factors on every sign-in path. Keep throttling and event order with the flow.

- Follow `events.go`. Dispatch `auth.AttemptingLogin` and then `auth.LoggedIn` or `auth.LoginFailed` for an attempt. A throttled attempt fires `auth.LoginThrottled` alone. Registration fires `auth.Registered` before login. Let `auth.Login` emit its own event once. Impersonation uses `event.Muted`.
- Fold case and accents with `accountflows.LoginKey`. Count attempts against a `rate.Limit` with `rate.Attempt` before checking the answer. When only failures count, use `cache.Lock` around the check and the hit. Otherwise concurrent requests could all pass.
- Take an email for password resets regardless of `LoginField`. Return an error from the link callback if panel access fails. Laravel can then discard the token without reporting a sent link.

## Read records for a viewer

`scope(ctx)` applies tenant ownership, the host's `Scope`, then its `QueryFunc`. An error of a host's function travels in the query's arguments, so whatever reads the query returns it: see `rows.NarrowedOr`. An owned resource yields no records outside a tenant. Use `scoped(ctx)` for ordinary reads and respect the relation and trash scopes. The host can call `ScopedQuery` to get an error for a missing tenant. Put SQL that varies by engine in `internal/dialect` and inspect the connection's dialect. Leave driver selection to the application.

Project only the route key, title and attributes a viewer needs. Withhold denied data even when a hidden field refers to it. Let `encoding/json/v2` apply embedding, tags and custom marshalers. In `internal/wire`, `Writer` encodes the record and picks the requested members with a `jsontext.Decoder`. The page writer represents integers outside JavaScript's safe range as strings. Give a changed record a fresh writer. Never share one across goroutines.

### Reuse a decision within a read

`asksOnce` marks GET and HEAD requests. In `user_decisions.go`, `decidedOnce` distinguishes the policy or page, ability, user, tenant and panel. Inertia can share props before the tenant is known. Obtain the page request via `pageOf` before evaluating a policy in shared props.

Start a page read with `pg.reading()`. Then `pg.authorize` can reuse its answer for the same record and ability. Give relation managers, sub-navigation and discussions the record that the page loaded. Ask again on a write. A decision can depend on a value or count the write changes.

### Give each schema its key

Follow `schema_answer.go` when adding anything that changes what the viewer sees.

1. Start with the booted declaration. `userTables` resolves the table for this viewer. Use that view for rows, counts, exports, actions, the HTTP API and MCP. Collect request-dependent labels, policies, field adjustments and action settings in `schemaAnswer`.
2. In `schemaProp` collect page-specific `schemaChanges`. `schemaKey` uses `onceKey` to hash the revision, answer, changes and broadcasting state. Instances of one deployment must agree on the hash. Navigation and user menu keys also depend on content.
3. Build the schema inside the once prop when the client lacks that key. Derive its icon drawings from the result. If a callback here could return different answers for two users, evaluate it before computing the key. Cover personas and locales in `examples/demo/tests/panel/schema_keys_test.go`.

## Validate one submission

Carry what the caller wants to check with the submission. One request can produce a check, a section save, a whole form and a cell edit. Each must keep its own fields and rules even when they share a context. Follow `TestWritesOfOneRequestSeeNothingOfEachOther` in `writes_test.go`.

### From the request to the value

In `precognition.go`, `handlePrecognitiveRequests` reads `Precognition-Validate-Only` and removes it before Laravel tries to match field names. It puts the parsed check on the request context for the handler. `precognitionOf(r)` returns a `*validate.Precognition` or nil. Only the request handler should use that context to decide what this submission checks.

- For a resource page, `sentWrite` in `write.go` puts the check in `write.check` alongside the kind, JSON values, version and upload session. Send that value to `store` or `update`. Preserve numbers with `map[string]jsontext.Value`.
- For an action modal, `sentRun` in `run.go` fills `actionRun.check` alongside the bound action, modal values, version and upload session. For a bulk run it reads the modal's `input` separately from the selection.
- For a schema page, pass the check to its form at the handler. Keep request handling for account flows at their own boundary too. Programs and jobs can supply values directly. A nil check means an ordinary save or run, even when the context carried a check for another submission.

Use `writeKind` for differences between writers. `writeForm` and `writeReplica` cover the whole input. On update, `writeSection`, `writeCell`, `writeProgram`, `writeUndo` and `writeImport` write only the fields supplied. `isFormless` accounts for an import or replica that had no extra form to fill. Keep these choices on the value. Avoid synthesizing a page request for a program.

### One validator for every form

Call `validate.Check(ctx, form)` in `internal/validate` for resource forms, action modals, dialog options, schema pages, join rows, registration, account pages and rich-content blocks. Build a `validate.Form` with the bound inputs, operation, values and stored data. Set `Asked` from the write or run. The validator and related checks must never look up a submission's Precognition state on the context.

1. Clean the submitted values. Apply create defaults and use stored values when evaluating an edit. Resolve abilities and expressions to determine what submits. A forged value for a hidden, disabled or unwritten field must stay out.
2. Bind the input to a scratch struct of wire types. Rules on a named field can read other fields, so the binder sees the whole input. Laravel validates a request body, so keep `requestOf` inside the validator. Use `validate.Query` for query parameters. Use the check to select rules and filter failures, including those on nested paths.
3. Validate the fields and their items, then check choices against server options. A partial edit can invalidate a choice the client left untouched. See `EveryChoice` in `writes.go`. The panel supplies `validate.WithChosen` and `validate.WithOffers` on the request context because those rules apply to all its writes.
4. Return errors by field with a 422. On success `validate.Checked` keeps the cleaned values in `Sent` and the typed input in `Wire`. `Validated` indexes fields whose rules ran. `Written` indexes fields to copy. Keep the distinction when adding a rule.

For a typed destination, call `Checked.Into` with a pointer to a value of the probe's type. It copies only `Written` fields, runs each applicable `Dehydrate` and leaves the other destination fields intact. Propagate its error. Resource writes use `r.take` to distribute those same fields between the record and extra input.

In `writes.go` pass `w.check` through `validate.Form.Asked` and `checkRelated`. A check finishes at step validation before file storage, write hooks or persistence. Answer through `precognitionResponse`. It expects the successful stop, `errPrecognitionValid`, and treats a normal write result as an error. A successful check returns 204 with `Precognition-Success`.

## Apply the write

Follow the order in `writes.go` when placing a hook or a replacement. Return a hook error immediately.

- **Create.** Validate and store files. Apply `FillOnCreateFunc`, `MutateBeforeCreate` and `BeforeCreate`. Fill ownership and relation keys, and write a belongs-to layout's record, whose key the record takes. Insert the record or call `CreateRecordFunc`. Write the other related values, call `AfterCreate` and dispatch the event.
- **Edit.** Check `FormLockedFunc`. Validate the input and related values, then store files. Call `MutateBeforeSave` and `BeforeSave`. Write a belongs-to layout's record, then update the record or call `SaveRecordFunc`. Write the other related values, and touch `updated_at` when one whose change moves it changed alone, before `AfterSave` and the event.

A value beside the columns is a related value: a belongs-to-many field's links, a repeater's join rows, a has-many repeater's items, a layout's record, a relation manager's join row and a plugin's value. `related_values.go` gives each the `relatedValue` interface, through which the write path loads, narrows the access, checks, writes before or after the row, versions it and reports its change. Add a kind there, never as a branch of `writes.go`.
- **Delete.** Read the files that the record holds with `recordFiles`. Call `BeforeDelete`, delete the record or call `DeleteRecordFunc`, then call `AfterDelete`, queue the files with `deleteAfterCommit` and dispatch the event.

A hook can change a stored column through `FormData.Set` only when a field writes that column. `FormWithExtra` adds a second probe through `Probe.WithExtra`. Fields marked `Extra` use their JSON names. Keep their values separate in `written` and expose them to hooks through `written.hooked` and `form.Extra`. Skip them when walking model columns.

For a version comparison or a form lock, follow `updateRecord` into the transaction. Read the scoped row again with `LockForUpdate`. Authorize that record and check the lock again. A version can come from the `Version` column, `updated_at` or a hash of edit attributes. A related value whose `hashed` says so, as a has-many repeater's items and a manager's join row, adds its rows to the edit page's version. Lock those rows with the parent. Return `*conflictError` for a stale save so each caller can choose its response.

Dispatch through `dispatchWrite`. Outside a transaction, a listener can fail after the database saved the record. Report that failure without losing the successful write. A relation manager uses its own form, rules, hooks and toasts. Check both paths when the same rule must apply on the related resource's own pages.

### Settle uploads

Use `uploadTarget` on the `uploads` route to locate the field in a resource form, page or modal. Authorize the target and apply the field's rules before issuing a token. Files wait in the user's directory under `halogen-tmp` for up to 24 hours. Pass the upload session through the write or run. Consume form tokens with `upload.StoreForm`.

An insert or save with file fields uses `db.Transaction` even when panel-wide transactions are off. Defer `stored.Settle(ctx, err)` in a closure that sees the final error. Call `stored.Hold(ctx)` when a write could start referring to the stored files. Follow the enclosing transaction until its outcome is known.

- On commit remove temporary uploads, replaced files and, through `record_files.go`, the files of a deleted record that no other row holds.
- On rollback remove the copies.
- Keep all files if the outcome is uncertain or an operation outside a transaction fails after `Hold`.

Use a private `FilesDisk`. Boot checks the configured upload, export and import disks. Reject a missing disk. A visibly public disk needs the host's explicit `AllowPublicFilesDisk`. The panel can't determine a remote bucket's policy.

## Prepare and run an action

A host implements `action.Record` with `Definition`, `Authorize` and `Handle`. Pass that value to `action.NewRecordAction` for each placement. The returned builder satisfies `action.Item` through its binding and lets that placement configure a trigger and modal. The host's implementation by itself lacks the binding.

### Modal input

The builder sets `bind.Action.NewInput` to a function returning a pointer to a fresh value of the modal input type. Keep validation in `pg.prepare`. Its `modalInput` helper calls the factory and, for a modal with fields, passes `run.check` to `validate.Check` as `Asked` with `schema.OperationCreate`. `Checked.Into` fills the pointer. Return the value to the run and apply `pg.withSelection`. A nil factory means there is no typed input.

Authorize the caller before answering a question about the modal. `pg.asked` handles live state at `{action URL}/form-state` and choices at `{action URL}/fields/{field}/options`. For Precognition it builds the run, calls `pg.prepare` and answers with `prepared`. Stop there. See `TestARunsModalValidatesAsTheRunAsks` in `run_test.go` for a check that differs from the request's.

Resolve a relationship select with its query and the related resource's scope and policy. Check submitted choices with `validate.Choices`. At boot `modalProblems` catches a relationship whose model lacks a resource.

### One execution path

Pages, programs, queued jobs and download links call `pg.run`. Put the target in `actionRun.on` before calling it. The run carries its input, versions, upload session and check together. Dispatch by the target so rules shared by callers live in one place.

| Call                                   | What it runs on                                                                                                                                                                          |
| -------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `pg.run(r, run.at(place))`             | No record. The `runPlace` identifies the resource, page or panel and supplies its scope. There is no record lock. Use a transaction in `Handle` if several writes must succeed together. |
| `pg.run(r, run.onRecord(key, record))` | One record. Read the current row again and compare a supplied version under lock for `RequiresVersion`.                                                                                  |
| `pg.run(r, run.onKeys(keys))`          | A selection. A collection handler receives the records together. Otherwise `Atomic` selects one transaction for the batch and `runEach` handles records independently.                   |

Store the modal's files before running the handler and settle them with its outcome. Return the action result or per-record outcomes in `runAnswer`. The HTTP API's `unlinkEach` calls `runEach` directly so a refusal to detach or dissociate one record leaves the others eligible.

For an all-matching selection, start `matchingKeys` with the scoped list query. Allow for excluded keys and read one extra to detect overflow. Check `MaxSelectableRecords` and the queue's separate `maxQueuedRecords` limit. Use explicit keys for a store.

### Work that crosses a queue

Capture the panel, tenant, resource, parent or relation, user key, locale and time zone in `origin` in `origin.go`. A job, workflow or listener has to recover that context without the page request. `registeredPanel` finds the panel in the application's registry. `restoreRequest` recreates the request and `admitAgain` checks panel and tenant access. A user can lose either before execution.

Use `jobError` and `stepError` to end retries for missing records and denials. Exercise a change in access between dispatch and execution with the framework's fakes.

## Send the page

Define props in `internal/pages`. Name the struct after the contract definition without its `Props` suffix. Render a typed page with `inertia.RenderPage`. Use `pages.Render` when the page needs keys such as `widget:{name}` that only exist at render time (LG22).

Use the contract's `schema` type for an ordinary prop and `schema.Nullable[T]` where absence differs from JSON null. A lazy, deferred, optional, once or live prop takes `*inertia.Prop` with `omitzero`. A nil prop must be left out. Check that a page doesn't declare a shared prop again, since the page value would overwrite it.

Registration encodes the fixed portion of `panel`. In `share` withhold user data until admission, including on error pages. When two props read the same data, let both call a function built with `sync.OnceValues`. Reloading one badge should leave an unrelated list query untouched.

Send icon drawings alongside the props that refer to them. `icons.Of` in `internal/icons` visits the properties the contract names. `icons.Named` takes a list of icons and `icons.Prop` builds the page's `iconNodes`. Include drawings with each independently loaded prop. For a row, `recordIconNodes` combines icons from its cells and action states.

### Labels and notifications

Keep core and official plugin catalogs complete in English and Vietnamese (D82). Change both `packages/core/lang/en.json` and `packages/core/lang/vi.json` at the repository root when adding a core message. English defines the keys and fallback. Vietnamese uses `.other` for every count, so the English `.one` form doesn't require a Vietnamese counterpart.

CI copies the files to `go/internal/lang` so the published module can embed them. Edit the sources. `internal/lang/lang.go` embeds each file, and `messages.New` loads `lang.English()` and `lang.Vietnamese()` and checks coverage before the host's overrides. See `TestTheVietnameseCatalogWordsEveryMessageOfHalogens` in `examples/demo/tests/panel/languages_test.go`. CI also copies The Forge's own words and overrides from `examples/forge/lang`.

- Offer Vietnamese with `Locale("vi")` or `Locales`. `Translations` adds another locale or overrides core messages. Unspecified keys keep their translation or use the fallback.
- An application's and a plugin's own words are translated by Laravel's `lang/<locale>.json` files, by their English text. A plugin registers its embedded files with `Registrar.Translations` in `Install`. Official plugins ship `lang/vi.json`. `halogen:doctor` lists what a panel's locale leaves in English.
- Resolve notification titles in the request's locale. Return any error from `halogen.NewNotification(title).Send(ctx)`. The collector flashes the notifications together under `toasts`.

### Renderer, view and assets

`Renderer` embeds `laravel.Package`. Its `Bundle` method supplies a `RendererBundle` with an ID, npm package, styles, built files, shared modules and generator stubs. `RendererBundle.Check` compares the schema version in `version.json` with the module's. The panel registers the renderer, whose `Register` calls `RendererBundle.Serve` to serve `/vendor/halogen-<id>/`. A renderer's package declares its bundle and leaves the rest to that. Keep framework names within renderer packages and examples (D57). Check that boundary with `npm run neutrality:check` and the bundle with `halogentest.AssertRendererConforms`.

`views/app.html` calls `layout.Of` for the panel or login shell during loading. Supply navigation groups with their own `iconNodes`. Use the manifest through `Bundle.Preloads` in `internal/bundle` for the entry and initial page chunks. Preload the locale module too. `Bundle.Prefetches` supplies other pages. The import map lets asset modules share core, the registry and the renderer's framework.

Follow `currentVersion` in `assetmodules.go` for the Inertia version. It combines the renderer bundle hash with the theme, stylesheets and asset modules. Check changes to a host file in debug mode. The shared asset cases live in `conformance/http/assets/` at the repository root.

| Asset             | Serving rules                                                                                                                                                                                                                                                                                                                  |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Embedded renderer | `RendererBundle.Serve` in `renderer.go`. It uses `bundle.Brotli` for a client accepting Brotli when the build contains a compressed copy. Other files can use gzip on demand.                                                                                                                                                  |
| Public host file  | Register themes, styles, asset modules and their chunks through `assets.ServePublic`. Cache compressed data and serve a matching content hash as immutable. Debug mode rereads files. `assets.CurrentURL` supplies the current hash.                                                                                           |
| Locale module     | In `locale.go` encode the merged catalog as a deterministic ES module. `assets.Generate` hashes and compresses it. `panel.catalogURL` returns `{panel}/lang/{locale}.js?id={hash}`. Include tenant domains. Serve a matching hash as immutable and return the current module with `no-cache` for an absent or mismatched hash. |

`Panel.SSR` opts into the application's Inertia rendering server with `INERTIA_SSR` configured. Decide whether to render in the browser before returning a response. Laravel attempts server rendering in the response's `Then` after middleware returns.

- In `stack.go`, `rootView` calls `inertia.WithoutSSR` when SSR is off. Guest and custom pages use `pages.RenderInBrowser` even when it's on.
- Paint the shell in `views/app.html` only when `.SSR` is false. That covers a failed server render too.
- `ServerRendering` returns an `ssr.Rendering` containing the renderer's server module, which the host passes to `SSR` from a package of its own (`react/ssr`), locale messages and the asset version. `halogen:ssr` and the doctor use `internal/ssr` to write and check the files in `bootstrap/ssr`.

## Serve programs

Keep the two MCP servers separate. The development command describes a local application. The panel server acts for an authorized user.

### Development tools

Guard `halogen:mcp` with the `halogen_dev_mcp` build tag. `development.go` exposes panel hooks through `internal/development`. `development_docs.go` embeds `docs`, CI's copy, behind the tag. Keep tool handling and docs search in `internal/devmcp` and isolate SDK imports in `console/mcp.go` and `internal/devmcp/stdio`. A host that omits the tag can leave out the transport and embedded docs.

Check `conformance/dev-mcp` at the repository root. `server.json` defines tool names, inputs and answers. Change both embedded copies with it. Use `cases.json` for calls and `search.json` for docs search. Apply `internal/redaction` so tool answers omit the same private values as schema snapshots. Exercise tools directly with `halogentest.NewDevMCP`.

### Panel tools and HTTP API

A host registers `mcp.New()` to serve panel tools. Keep the transport in `internal/mcpserver` and pass calls, tasks and answers through `internal/mcpwire`. Trace a call from `mcp_*.go` to `tools.go`. Match tool names, inputs and errors to `docs/ai-and-api/mcp-server.md#ai-tools`. Use `toolError` from `tools_errors.go` to tell callers what to correct. Exercise the routes with `halogentest.NewMCP`.

Check settings for `ai`, `api` and `mcp` in `ai_access.go`. Follow credentials, scopes and limits into `ai_server.go` and `ai_operations.go`. For tokens and consent, read `ai_account.go`, `oauth_consent.go`, `oauth_servers.go` and `internal/oauth`. Check which servers the token covers.

A `toolbox` serves a `caller` with a user and an `ai.Grant`. The assistant and MCP share `tools*.go`. The HTTP API and the tools share resource operations in `exposed*.go`. Use the same reads, `store` and `update` for writes, and `actionRun` for actions. Each call carries its own selection and query. Two list calls within one assistant run can search different terms.

Check resource exposure, credential scope, policy, tenant and record scope. Neither `AI` nor `API` exposes anything by default. `bindAdditions` applies the host's `OpenToAI` for each panel in `p.ai.exposures`, and `resource.exposure` reads the result. A closed resource and an out-of-scope record both appear missing. Respect hidden fields when filtering, aggregating or sharing a form too.

`mcp_screens.go` offers `show-screen` to a client that declares MCP Apps, or whose session's ID says that it did at `initialize`. That ID opens nothing that a client couldn't declare. `screens_card.go` sends only what a program reads, and leaves out what the host's functions compute of a record where the resource withholds a field. The document comes from the renderer's `Screen`, holds nobody's data, and has its hash in its address.

Ask for confirmation after access checks. MCP confirms destructive calls and actions requiring confirmation. The assistant sets `asksEveryWrite` to propose every write. Include only authorized records in a bulk proposal. At approval check the frozen call again.

### Assistant conversations and screens

Configure `Panel.Assistant(assistant.New())` and supply the required store through `Panel.Conversations`. `assistant.NewConversations` encrypts titles and messages. Pass the result of `assistant.NewScreens` to `Panel.Screens` for saved queries.

- **Providers.** A provider implements `assistant.TextProvider`. See `NewAnthropic`, `NewOpenAI` and `NewOpenAICompatible` in `assistant`. Explicit `Provider` and `ProviderFunc` settings take precedence. `registerAI` uses `providers.FromEnv` to read `AI_PROVIDER`. An unset value selects none. Without a provider in code, a bad setting leaves the assistant off and the doctor reports it.
- **Requests.** `assistantProp` exposes `panel.assistant` only with access, a provider, the required tenant and no impersonation. Use `reading(route)` for `assistant.conversations.*` routes so streams release the session lock. A full visit to a call's screen ages the flash. Follow `docs/shared/assistant-protocol.md` for the wire.
- **Runs.** Start work with `web.Request.Background` in `assistant_run.go`. Set the origin kind to `schema.ActivityOriginKindAssistant` and identify the conversation on writes. Allow one active run per conversation. Save completed parts and a heartbeat every second on the answer row. `assistant_follow.go` lets another server follow or stop the run. A running answer silent for over 30 seconds reads as interrupted.
- **Limits.** Allow five minutes per run, eight calls per step, twenty per run and four concurrent reads. Count `RateLimit` by user and panel. `DailyTokenBudget` counts the user's tokens across the store's panels and tenants from the start of the panel's day. `halogen:prune` applies `Retention` to conversations and keeps two days of usage.
- **Calls.** Keep tool order stable for provider prompt caching. Append `show-screen` after shared tools, `get-shared-context` for shared context and `suggest-edits` for a shared form. Read `screens_show.go`, `assistant_shared.go` and `assistant_suggestions.go`. Put Halogen's instructions before the host's.
- **Approval.** End a step that asks to write with proposals valid for an hour. Describe each operation in `assistant_proposals.go`. In `assistant_approvals.go` accept one answer for each pending proposal and run approved calls through the toolbox.
- **Screens.** Persist the query. In `screens_resolve.go` resolve each part as the viewer and report faults at that part's path. Use `screens.part.unavailable` when a saved part is inaccessible. Only the owner can edit a saved screen. `screensNavigation` groups pinned screens under Screens.

## Check the change

Use `testing-halogen` to select the suite. Follow the maintainer's local limits and leave builds and suites to CI.

| Observable result                | Where to cover it                                                                                                                                                                                                                                                                                                       |
| -------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Wire data                        | Follow `contract/README.md`. Change `contract/v1` and both backend copies together. `halogentest` checks page props, partial reloads and JSON responses against the contract.                                                                                                                                           |
| Builder output                   | Declare each corpus file in `halogentest/parity`. Derive expectations from the contract. In `conformance/parity` record gaps with a phase in `known-missing.json` and intentional differences with a reason in `accepted.json`.                                                                                         |
| Behaviour every language shares  | Add a case under `conformance/http`. The Forge runs it through `HTTPCases.RunEach`. Each entry in the suite's `known-missing.json` must identify a case and phase. A listed case that passes fails the run.                                                                                                             |
| Application code                 | Use `halogentest` helpers such as `AssertPanelBoots`, `AssertResourceBoots`, `AssertResourceSmoke`, `AssertTenantIsolation`, `ReadList`, `ReadFormPage` and `ReadRelationManager`. Use `internal/testhook` for access beyond the public API. Ship assertions over Laravel's fakes for queued work and broadcasts (D35). |
| Invalid declarations             | Use a failing host fixture for compiler diagnostics. For boot errors configure an invalid panel alongside the package and assert the message. Use `halogentest.NewFixtureRenderer()` when the test draws no page.                                                                                                       |
| Assistant responses              | Script replies with `halogentest.FakeAssistant`, send messages and approve proposals with `NewAssistant` and check screens with `ResolveScreen`. In `conformance/assistant` use `streams` for events, `providers` for provider wires and `script.json` for The Forge.                                                   |
| Docs samples                     | `examples/shop/tests/scenes` compares Shop's declarations with `conformance/previews`. Keep the scenes frozen and trace a mismatch to its builder or a contract change.                                                                                                                                                 |

Match `gofmt` to `go.mod` for generic methods. Start the doc comment of a public package's exported name with that name. Match errors with `errors.Is` or `errors.AsType`. The module, the examples and the plugins share the root's `.golangci.yml`, which enables the standard linters, `errorlint` outside tests and `revive` in the public packages and the plugins.

Place a feature in The Forge where the magazine needs it. Rewrite the [coverage map](../../../examples/forge/coverage-map.md) with the declaration and tests in each implementation. Use Shop for guide samples. When a capability is missing, record a task in the owning phase before trying to demonstrate it.
