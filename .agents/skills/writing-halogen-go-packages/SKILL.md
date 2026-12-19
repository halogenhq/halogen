---
name: writing-halogen-go-packages
description: Use when changing Halogen's Go module in go/, including its Laravel packages, panel, resources, builders, accounts, tenancy, plugins, renderer, API, MCP servers, assistant and test kit. Explains how to seal a builder with internal/bind, resolve field pointers at boot, keep a resource's settings separate from its resolution, and carry a change through validation, writes, page props, translations, queued work and conformance tests. For an example application's own domain, use the Laravel for Go skills.
---

# Writing Halogen's Go packages

Work in `go/` for `halogenhq.dev/halogen`. The module and the Rust crates implement `contract/v1` and answer the same HTTP cases. Start with the exported declaration a host calls. Follow it through registration to the code that handles a request or a job. A setter often has only a few lines because the work happens in those other two places.

For a Laravel API, run `.agents/skills/writing-laravel-go-apps/scripts/docs-path.sh` from `go/`. Read the guide for the version the module resolves and the source beside it. Cite the `file:line` you rely on. Start with `packages.md`, `routing.md`, `middleware.md`, `inertia.md`, `validation.md` or `database.md`. Use public APIs only. The LG entries in `roadmap/README.md` explain the framework gaps, and `roadmap/spike/s6-go-edition.md` records the design of the Go edition.

## Where a change goes

Paths in this table start in `go/`. Read the package comment in `internal/` before deciding where two packages should share code.

| Concern                         | Start here                                                                                                                                                                                                                                                                      |
| ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Panel settings and registration | `panel.go`, `typed.go`, `branding.go`, `sidebar.go`, `locale.go`, `icons.go`, `renderhook.go`, `panel_domain.go` and `panel_middleware.go`. Follow a rejected setting to `boot.go` and `plugin_settings.go`                                                                     |
| A request                       | `routes.go` selects the handler and guards. `stack.go` composes the middleware, `internal/panelsession` controls session writes, and `csp.go` sets the policy. See `share.go`, `toasts.go` and `error_notifications.go` for what reaches the page                               |
| Accounts                        | `auth_options.go`, `login.go`, `password_reset.go`, `email_verification.go` and `account_pages.go`. Hosts use `accounts`. The panel runs `internal/accountflows`                                                                                                                |
| Resource declarations           | `resource.go` holds the settings and their resolution. `resource_contract.go` defines what a panel accepts. Follow each feature into `resource_*.go`, and a store into `store_resource.go` and `store.go`                                                                       |
| What a viewer can read          | `schema_answer.go`, `user_decisions.go` and `record_decisions.go`. See `projection.go` and `internal/wire` for the attributes sent with a row                                                                                                                                   |
| Resource pages                  | `pages.go`, `page_view.go`, `states.go`, `options.go`, `option_form.go`, `summaries.go`, `list_groups.go`, `lazy_tables.go`, `scroll.go`, `editable_columns.go` and `reorderings.go`                                                                                            |
| Writes                          | `write.go` defines the input. `writes.go` applies it with `internal/validate`, `precognition.go`, `extra_input.go`, `children.go`, `related_values.go`, `upload.go`, `softdeletes.go` and `events.go`                                                                           |
| Actions                         | `actions.go` places and binds them. `action_runs.go` and `selection.go` prepare runs for `run.go`. See `queued.go` and `resource_undo.go` for a queued run and an undo                                                                                                          |
| Other pages                     | `relation_manager.go` and `relation_pages.go` for a manager, `schema_page.go`, `record_page.go`, `custom_page.go`, `dashboard.go` and `cluster.go` for pages and their groups                                                                                                   |
| Tenancy and extensions          | `tenancy*.go` and the host interfaces in `tenancy`. For plugins, themes and components see `plugin*.go`, `assetmodules.go`, `renderer.go` and `custom_elements.go`                                                                                                              |
| Access for programs             | `ai_access.go` checks the settings from `ai`, `api` and `mcp`. `ai_server.go` and `ai_operations.go` handle credentials, scopes and limits. See `ai_account.go`, `oauth_consent.go`, `oauth_servers.go` and `internal/oauth` for tokens, consent and the servers a token covers |
| Records and tools               | `exposed*.go` serves the reads, schemas and runs shared by `api_*.go` and `mcp_*.go`. `tools*.go` implements the tools shared by MCP and the assistant                                                                                                                          |
| Assistant and screens           | `assistant` supplies settings, providers and stores. `internal/providers` reads the environment. Follow a conversation through `assistant_*.go` and a screen through `screens_*.go`                                                                                             |
| Development server              | `development.go` exposes a panel through `internal/development`. `internal/devmcp` implements the tools and docs search, `internal/devmcp/stdio` the transport and `console/mcp.go` the command                                                                                 |

Builders live in `form`, `table`, `entries`, `action`, `widgets`, `export`, `imports` and `navigation`. They can share types through `internal/bind` without importing the root package. Keep workbook code in `export/xlsx` and `imports/xlsx` so hosts that use other formats can leave out the workbook library.

The root package defines interfaces for stores. `activitylog`, `collaboration`, `databasenotifications`, `discussions` and `savedviews` implement them in the host's database. Follow the feature from its root files, such as `activity_log.go` and `discussion_routes.go`, into the store.

`console.New[U]()` supplies the commands, including the generators for migrations and application code. Go stubs live in `console/stubs`. A renderer supplies its own stubs through its bundle. Keep the shared repository files in `console/stubs/plugin` byte for byte with `rust/halogen/src/console/stubs/plugin`.

## Names

Use the [vocabulary and setter grammar](../halogen-components/references/vocabulary.md) for the concept and its spelling in both editions.

- A constructor such as `form.NewTextInput` returns a pointer. Pass children as variadic arguments, as in `form.New(fields...)` and `halogen.NewRelationGroup(label, managers...)`. Chain through pointer receivers. Avoid functional options.
- Let a host declare `panels := halogen.For[models.User]()` once (D77). Put a constructor that needs the user type and can't infer it on `Typed[U]`, beside the type it builds. Examples are `panels.NewResource[models.Product]()` and `panels.NewDashboard[F](slug)`. Keep `NewPanel(id, access)` and `NewPage[D](title, access)` as functions because the ability supplies the user type.
- Use method type parameters where the caller chooses a tenant model, a field type or the kind of label. See `Tenant[T]()`, `Version[V](field func(p *M) *V)` and `ModelLabel[T i18n.Words](label T)`. Let a host's function return its concrete builder, as in `func(p *models.Product) *form.Form`.
- Use `X` for a value or flag and `WithoutX` to turn off a default. Never take a boolean switch. Use `XOn` for an operation, `XWhen` for an expression, `XFunc` for a server callback, `XFor` for an ability and `XFrom` for a container size.
- Give a callback that reads the request or does I/O a leading `ctx context.Context` and an error result. A pure formatter can take the record alone. A resource's `QueryFunc` takes the context, query and user and returns the narrowed query. Keep lifecycle names such as `MutateBeforeSave`.
- Reserve `Slug` for the setter. Name a reader for its result, such as `Labels`, and start a predicate with `Is`, `Has`, `Can` or `Should`. Preserve initialisms.
- Define wire enums in `schema` alone (D71). Include the type in each constant, as in `schema.OperationEdit` and `schema.StatusSuccess`. `go generate ./schema` reads the contract's Lucide names and writes the `schema.Icon` constants in `schema/icons.go`.
- Accept display text as `T i18n.Words`. `messages.WordsOf` in `internal/messages` returns the words available at boot and a label pointer for a catalog entry. Keep both so each viewer reads the label in their locale.

## The engine and its shells

Use generic types to check the host's declarations. Put the shared implementation on a type without type parameters so a query, loop or boot check compiles once. `Panel[U]` points to a `panel` through `engine`, `Resource[M, U]` to a `resource` and `RelationManager[O, R, U]` to a `relationManager`. Pages, dashboards and source tables follow the same division.

A setter on the typed shell wraps the host's function and stores it on the engine. A getter delegates to the engine. Keep the conversion in the shell even when the host supplies a callback that runs much later.

- A record crosses into the engine as `any` holding `*M`, a user as `auth.Authenticatable` holding `*U`. Use `rows.Model`, `rows.Rows` and `users.Users` for the operations on models, queries and users.
- Convert with `As`, `Held` and `HeldAll` in `internal/rows` and `internal/users`. Pass a possibly nil pointer through `Held`. A typed nil inside an interface would look like a present record or a signed-in user.
- Preserve absent callbacks. The wrappers `hookOver`, `readOver` and `valueOver` in `resource_hooks.go` return nil for nil. Keep the result in a field of its function type so the engine can test whether the host supplied it.
- Use type constraints when the caller knows both types. Where two declarations meet only at boot, keep the `reflect.Type` of each and compare them there. A navigation item can take functions over a user without carrying `U` itself. Record those types in `users.Taken` and call `Check` when binding the item. Include the item and panel in an error. Check items built during a request there too. `users.As` panics on the wrong user type.

## Fields and the probe

A resource calls the host's form, table and infolist functions with a pointer to a zero value of the model. In `form.NewTextInput(&p.Name)` the compiler checks the field and its type. At boot `bind.Probe.Resolve` matches the address and type against the fields Laravel reads with `db.Fields`, including the model's `db` tags. A pointer into another value of the same model doesn't name a field on this probe.

Keep each set of field pointers with its probe. A repeater item, a block and an action's modal each have their own input type. `bind.ProbeOf(record)` can also resolve fields on a populated record. `form.FormData` uses `ResolveWriteOnly` for `Get` and `Set` so a write can reach a column omitted from the record's JSON. Use `ResolveRelated` for a related value with a JSON name and no column.

### Sealed bindings

Follow `internal/bind/bindings.go` when adding a builder or an interface that accepts one. A **binding** gives the builder a method the panel can call. A **binder** requires that method in the receiving interface. Both packages embed their side under an unexported alias. The aliases keep the promoted methods out of host documentation. Only Halogen's builders supply the bindings. A host can't import the internal types in the method signature to implement it independently.

Trace a table from `table/table.go` to `resource.go`.

1. In `internal/bind`, `TableBinder` requires `BindTable(probe *Probe, title string) (Table, error)`. `TableBinding` is a function type with that signature. Its `BindTable` method forwards to the function. Reuse the pair for another builder of the same kind. For a distinct kind, define the pair beside it.
2. In `table`, declare `type tableBinding = bind.TableBinding` and embed `tableBinding` in `Table`. Put the work in `(*Table).bindTable`. In `table.New`, allocate the builder, set `t.tableBinding = t.bindTable` and return `t`. Initialize the binding on every construction path. The method value captures the pointer whose setters will finish the declaration.
3. In the receiving package, declare `type tableBinder = bind.TableBinder` and embed `tableBinder` in `TableSchema`. Use that interface as the constraint in `Resource.Table[T TableSchema]`. A host can return `*table.Table`, and `tableOver` calls the promoted `BindTable(probe, title)` on the result. Return binding errors to the boot checks.
4. For an interface that should reject a host implementation, add the offending assignment to `go/testdata/hostbinders/main.go` and check its specific compiler diagnostic in `TestAHostsOwnTypeIsNoBuilder` in `go/resource_contract_test.go`. The fixture's table has the wrong signature for `BindTable` and its `publish` lacks `BindAction`. An unrelated build failure must never satisfy the test.

Use the receiving package to find the right binder.

| Where the builder goes            | Interfaces                                                                                                                     |
| --------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| A resource, dashboard or transfer | `TableSchema`, `FormSchema`, `WidgetItem`, `ExportSchema` and `ImportSchema`. The alias `widgetBinder` names `bind.WidgetItem` |
| Access and server settings        | `AIAccess`, `APIAccess`, `APIServer`, `MCPServer` and `AssistantSettings`                                                      |
| Actions and modal content         | `action.Item`, `form.Action`, `form.RecordHeaderAction` and `action.InfolistSchema`                                            |
| An action on the signed-in user   | `halogen.PanelAction`, `accounts.PanelAction` and `navigation.PanelAction` all use `bind.PanelActionBinder`                    |
| A navigation target               | `navigation.Resource`, `navigation.Page`, `navigation.Cluster` and `navigation.Parent`                                         |

For a navigation item, menu item or builder, bind a pointer to its own data with `bind.NavigationItemOf`, `bind.MenuItemOf` or `bind.NavigationItemsOf`. This keeps `NavigationFunc` from allocating a method value for each binding on every request. The targets themselves carry the panel member through the bindings in `resource_contract.go`.

Use a concrete builder when the caller has only one choice. `accounts.NewRegistration` takes a form function returning `*form.Form`, and `assistant.Assistant.Widgets` takes `...*widgets.Item`. Keep the account bindings in `internal/accountsession`. Check optional pointers before invoking a promoted method. `Panel.Registration` accepts nil, while the resource's `AI` and `API` callbacks report a typed nil as a boot problem.

Pass data across packages through the binding. `form.FormData` embeds an alias of `bind.FormData`. A form passes `runState` to `BindFormAction` through `bind.FormActionBinder[*form.State]`. Entries register their binding through `Binds` on the embedded `form.Entry`, and an infolist uses `form.New(i.components...).BindInfolistLayout`. For modal content, `action.Definition.Content` accepts a function returning a builder constrained by `action.InfolistSchema`.

## Boot

A host lists `console.New[models.User]()` and its panels in `laravel.Options.Packages`. `halogen.NewPanel("admin", policies.ViewPanel)` takes an ID and a function returning the access ability. The panel registers its dependencies. Laravel can call `Register` repeatedly, including while collecting migrations. Each call must leave the same configuration.

`Panel.Check` and `Register` share the engine's `check`. Registration then claims the panel's ID and mount, registers icons, AI settings and packages, installs plugins and checks the configured disks. A panel with pages registers assets, listeners, views, middleware, routes and scheduled work. `WithoutUI` uses `registerWithoutUI` for the readiness probe, MCP and API routes.

- **Packages.** Use `app.Packages` for the renderer and stores that implement `laravel.Package`. Laravel registers each added package type once and gives an explicit application package precedence. Keep panel-specific state on the panel.
- **Application state.** `registry.For(app)` obtains the application's `registry.Panels` through `laravel.Builder`. Handlers, jobs and commands use `registry.From(ctx)`. A test process can run several applications. Never keep their mounts, stores or installed plugins in package variables.
- **Shared registrations.** `Panels.Keep` compares stores of the same type by value and names both owners if they disagree. `Panels.Install` admits the first installation of a plugin ID. A plugin's `Install` receives the registrar and can add packages there.
- **Errors.** Record invalid settings as the host supplies them with `p.engine.checks.problem`. Collect the rest while binding. Join problems with `errors.Join` so the host can correct several in one pass. Name the panel, resource or component, the missing setting and a concrete fix such as `Delete: policies.DeletePost`. Skip dependent checks on a resource that failed to boot.
- **Plugin settings.** A panel setter for a single value calls `p.engine.checks.sets("X")` so a plugin can't overwrite the host's or another plugin's choice. Use `hostOnly` for settings that weaken security or send data outside the application, including `Assistant`.
- **Policies.** Require list access, normally `ViewAny`, and `Create`, `Update` and `Delete` for a model resource. `View` falls back to `Update`. A reorderable table needs `Reorder`. An omitted ability must never grant access.
- **Required columns.** Follow `required_columns.go` to check that a create supplies a value for every required column. Exclude pointers, the key, `created_at`, `updated_at` and fields tagged `db:",default"`. Account for defaults and fields filled on create.

## The stack and the routes

Register routes with `app.Bare`. A host's web group may have its own Inertia middleware. Nesting the two compares a visit against two asset versions and can send the browser through repeated 409 responses (LG1).

Read `stack.go` from the outside in. `app.Middleware` gives the panel a pointer to the application's middleware configuration. Wait until the router asks for routes to read `p.web.Web`. By then the host has finished configuring the session, cookie exceptions and CSRF checks.

1. `internal/compression` wraps the response so documents and JSON can use gzip. Skip event streams, raster images, fonts and CSV downloads. SVG can use gzip. Set `Content-Security-Policy` inside that layer.
2. Use the host's `EncryptCookies` and `StartSession`. Preserve the panel's plain cookies. Put `panelsession.Write` before `panelsession.Start` so session writers take turns under the lock (D38).
3. Restore the user with the application's remember duration. `panelsession.Loaded` and `panelsession.Ended` run before Inertia and CSRF. An expired session on a JSON request, an Inertia write or a read-only visit can then return 401 while the browser keeps the unsaved form.
4. Resolve the locale, dispatch `LoggedIn` through `recordRememberedLogin` for an admitted user returning by cookie, and recover a tenant segment with `caughtTenant` where needed. Configure `inertia.Middleware` with the panel's view, shared props, version, error page and history setting.
5. `rootView` makes the panel available on the request context. Collect toasts, enter the account flows' scope and run the host's `ValidateCSRFToken` inside Inertia so an expired page can return with a toast. Finish with the panel's own `Middleware`.

Choose the guard in `routes.go`. Guest routes, signed-in routes and member routes differ. A member has passed panel access and any required second factor and email verification. `authorizeAccess` shares the access decision within the request for that user. Mount tenant pages and resources inside the group that identifies the tenant.

- Use `reading(route)` for endpoints that only read the session, including uploads, channel authorization, conversation streams and JSON reads. Precognition and partial reloads without `X-Halogen-Save-Session` also read. A user-initiated filter visit can send the header to save the session. Full visits age the flash.
- A session read can run beside a write. It saves nothing, consumes no toast and doesn't extend the session. A handler that changes the session during a read fails in tests and debug mode. Ask `halogen.IsSessionReadOnly` in middleware shared by both kinds of route.
- Use `precognitive(route)` for a panel endpoint that validates a form. It limits checks to 60 a minute. Respect `Precognition-Validate-Only` and answer through `precognitionResponse`. Unsupported panel routes reject a precognitive request with 400. A host's own routes use Laravel's `Precognitive`.
- Use the `open` router for login, reset, the second-factor challenge and other routes that a guest can reach. It omits `panelsession.Ended`. Lists opened by `GuestAccess` pass through the `Opens` check.
- Compose resource names as `halogen.<panel>.<slug>.<verb>` with `Prefix` and `Name`. Use `routeParams` for tenant parameters. When a fixed segment would compete with `{record}/{child}`, constrain a parameter with `routing.In` as the option form routes do. Put a record's reads under its key. Use `pg.resolve(r)` in handlers shared with nested resources and relation managers.

## Accounts

Expose settings, user interfaces and events in `accounts`. Keep the flows in `internal/accountflows` and the session data shared with `halogentest` in `internal/accountsession`. Start with `accounts.NewRegistration`, `accounts.NewMultiFactorAuthentication` or `accounts.NewProvider`.

Express a requirement on a user as a constraint when possible. `Panel.SocialLogin` accepts providers alone. Its type parameter requires `*U` to implement `accounts.HasSocialLogin[U]`, so omitting `FindForSocialLogin` fails at compile time. Pass the panel's callback through the client in `social.Options` on both the redirect and the return. Two panels may offer the same provider.

Every way to sign in must check panel access and the second factor. Keep the security event and throttle with the flow.

- Match the event sequence in `events.go`. A login attempt dispatches `auth.AttemptingLogin` followed by `auth.LoggedIn` or `auth.LoginFailed`. A throttled attempt dispatches `auth.LoginThrottled` alone. Registration dispatches `auth.Registered` before login. Let `auth.Login` fire its own event once. Impersonation uses `event.Muted`.
- Use `accountflows.LoginKey` to fold case and accents in throttle keys. Choose a `rate.Limit` and count with `rate.Attempt` before checking the answer. When only failures count, serialize the check and the hit under `cache.Lock`. Otherwise concurrent requests can all pass the same limit.
- A password reset always takes an email, whatever `LoginField` names. Return an error from the link callback when the panel denies access. Laravel can then discard the token without announcing that it sent a link.

## Resources

`Panel.Resources` accepts `PanelResource[U]`. In `resource_contract.go`, `declared()` identifies the declaration and `panelResource(*Panel[U]) *resource` gives the panel its engine. The unexported method ties the resource to the panel's user type at compile time. `PanelPage` and `DashboardPage` also declare `declared()` and carry the bindings their navigation targets need.

Use `Typed[U].NewResource[M]()` for a model. For records outside a model's table, `NewStoreResource` takes a `TableSource` and a key function. Implement the capabilities the pages need through `StoreFinder`, `StoreCreator`, `StoreUpdater`, `StoreDeleter` and `StoreVersioner`. Boot rejects a page the store can't serve.

### What belongs in the resolution

Keep two questions separate in `resource.go`. What did the host tell the resource to do? What did the panel learn when it bound that declaration to a model?

- **Setters write the declaration.** Keep the host's functions, policy, lifecycle hooks, rules and placements on `resource`. For example, `r.table` holds the function to bind a list. `r.actions` holds `placedActions`. Its `declared` array records the items at each place and `set` tracks which places the host configured. An explicit empty list can suppress defaults.
- **Boot writes the resolution.** Put derived state in `resolution`, reached through `r.resolved`. `boot` caches `booted` and `bootErr` there. `bootProblems` resolves the keys, title, version and owner fields, column rules, inputs, adjustments, step hooks, table, actions, entries, exposures and transfers. Boot and the panel's subsequent checks also prepare lens lists and select create forms.
- **Read the bound values.** The table is `r.resolved.list`. Boot fills `boundActions` in `r.resolved.actions`. Read actions by place from `r.resolved.actions.bound` and the form's step hooks from `r.resolved.stepHooks`. `r.resolved.declared` is the resulting `schema.Resource`, with `r.resolved.revision` for its schema key. Despite its name, `declared` here is an output of boot. Never put a viewer's policy answers in it.

Choose the copy operation by what will run next.

| Use                                                   | What carries over                                                                                                                                                                                                                                                |
| ----------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Another registration of the same records              | `Resource.Clone` copies the engine, remembers the original through `registered()`, sets `clone.resolved = resolution{}` and clips the managers and rules slices. Apply the clone's settings before it boots independently. `StoreResource.Clone` delegates to it |
| Booting a relation manager                            | `relationManager.boot` starts from the manager's declaration and adopts the related resource's policy, query and ownership settings. Initialize `inner.resolved` with only `parentKeys` from the related resolution, then boot the manager's own form and table  |
| Binding an existing registration to a parent or owner | Copy the booted resource with its resolution. `resource_nested.go` adjusts the copy's navigation and `relationManager.bind` supplies the owner                                                                                                                   |
| A select's create form                                | `option_form.go` copies the related resource with its resolution, substitutes the form's inputs, adjustments, hooks, actions and schema, and computes its revision                                                                                               |

When adding a derived field, put it in `resolution` so a clone starts without it even if the original has already booted. Check whether a more specific form or list needs to replace it on a bound copy.

### Reads and projection

`scope(ctx)` applies tenant ownership and then the resource's `QueryFunc`. An owned resource outside a tenant has no rows. Use `scoped(ctx)` for an ordinary read and follow the existing relation and trash scopes. Host code can call `ScopedQuery`, which reports a missing tenant. Put engine-specific SQL in `internal/dialect` and branch on the connection's dialect. The host supplies the driver.

Project a row to the route key, title and attributes the viewer needs. Omit denied values from the props, including values a hidden field would have used. Let `encoding/json/v2` handle tags, embedding and marshalers. `internal/wire`'s `Writer` encodes a record and reads the requested members in one pass with a `jsontext.Decoder`. The page writer sends integers outside JavaScript's safe range as strings. Give a changed record a fresh writer and never share a writer between goroutines.

## Validation and writes

Route every create and update through the resource's `store` or `update`, which take a `write` value. `write.go` carries input as `map[string]jsontext.Value` to keep every digit, plus the version, upload session and any Precognition check. `sentWrite` reads a page's submission, with the check that the middleware lifts from the request's headers onto its context. Only a handler reads that check. The engine reads the write. A program can supply its JSON directly.

Put differences between writers on `writeKind`. A whole form and a replica supply a full set of values. A section, editable cell, program, undo or import row can update just the fields it supplies. Keep these rules out of context keys and synthetic HTTP handlers, so that two writes of one request never see each other.

Every form validates through `validate.Check` in `internal/validate`: a resource's, an action's modal, a dialog's options, a schema page's, a join row's, a rich-content block's and the account pages'. Its `Form` holds the values, the operation and `Asked`, the only Precognition check that it reads. Clean the input, evaluate abilities and expressions to decide which fields submit, validate those fields over a scratch struct of their types, then check choices. `Checked.Into` fills a typed value with the fields that passed. Laravel binds the body of a request, so `requestOf` builds that request inside the validator. Use `validate.Query` for query parameters. Copy only validated fields to the record. The panel's choice rules, `WithChosen` and `WithOffers`, stay on the request's context, since they're the panel's, not the write's.

Follow the order in `writes.go`. An error from a hook stops the write. Precognition stops after validation, before storing files or running write hooks.

1. **Create.** Validate, store files, apply `FillOnCreateFunc`, then run `MutateBeforeCreate` and `BeforeCreate`. Fill ownership and relation keys. Insert the record or call `CreateRecordFunc`. Finish links and child records, run `AfterCreate` and dispatch the event.
2. **Save.** Check `FormLockedFunc`, validate the form and related values, then store files. Run `MutateBeforeSave` and `BeforeSave`, write links, update the record or call `SaveRecordFunc`, write children, run `AfterSave` and dispatch the event.
3. **Delete.** Run `BeforeDelete`, delete the record or call `DeleteRecordFunc`, run `AfterDelete` and dispatch the event.

`FormData.Set` can affect a stored column only if a form field writes it. With `FormWithExtra`, attach a second probe through `Probe.WithExtra`. Its fields use their JSON names and carry `Extra`. Keep their values separate in `written`. `written.hooked` makes them available to hooks through `form.Extra`. Skip extra fields when walking the model's columns.

For a version check or a form that can lock, use the transaction in `updateRecord`. Read the scoped record again with `LockForUpdate`, authorize the current record and check the lock again. Compare the submitted version with the model's `Version` column, `updated_at` or a hash of the edit attributes. A has-many repeater adds its children to the form version. Lock them with the parent when comparing versions. Return `*conflictError` on a stale save and let the caller translate it into the response for that interface.

Use `dispatchWrite` for events. Outside a transaction a listener can fail after the database has saved the record. Report the listener error and preserve the successful write. A relation manager runs its own form, rules, hooks and toasts. Enforce a rule in both places if it must also hold on the related resource's own pages.

## Uploads

Support a file field at both ends of the write. The panel's `uploads` route uses `uploadTarget` to locate the field in a resource or page form or an action modal. Authorize the target and apply the field's rules before issuing a token. The upload waits up to a day under the user's directory in `halogen-tmp`. Consume the token through `upload.StoreForm` when saving.

Create and save with file fields use `db.Transaction` even without panel-wide transactions. Defer `stored.Settle(ctx, err)` in a closure that sees the final error. Call `stored.Hold(ctx)` when the write can start referring to the files. Settlement observes the enclosing transaction through the end of the unit of work.

- On commit remove the temporary uploads and replaced files. On rollback remove the copies.
- Keep all files if the transaction outcome is unknown or a write outside a transaction failed after `Hold`.

Use a private `FilesDisk`. Registration checks the configured disks for uploads, exports and imports. It rejects a missing disk and any visibly public disk unless the host opts into public access with `AllowPublicFilesDisk`. Only the host can set that exception. The panel can't inspect a remote bucket's policy.

## Actions

Keep the host's action separate from its placement. A host implements `action.Record` with `Definition`, `Authorize` and `Handle`. It passes that value to `action.NewRecordAction` and can customize the trigger and modal at that place. The returned builder satisfies `action.Item` through its binding. The host's action alone doesn't.

`actionRun` in `run.go` carries the bound action, the modal's values and the input that `prepare` makes of them, the versions the caller saw, the session for uploads, the run's Precognition check and what it runs on. A builder declares its input's type through `bind.Action.NewInput`, and `prepare` validates every modal. Pages, programs, queued jobs and download links run an action through `pg.run` alone, which stores the modal's files and settles them with the run. Put a rule where every caller will encounter it.

- `onRecord` runs on one record. For `RequiresVersion`, compare against the record read again under a row lock.
- `onKeys` runs on a selection. A collection handler receives the records together. Otherwise each record has its own transaction unless `Atomic` puts the whole run in one.
- `at(place)` runs on no record. A resource or page action has no record lock. Give `Handle` a transaction when its writes must succeed together.

For an all-matching selection, `matchingKeys` starts with the scoped list query. Read enough to allow for the excluded keys and one extra record to detect overflow. Respect `MaxSelectableRecords` and the separate queue limit `maxQueuedRecords`. A store takes explicit keys.

Authorize the run before answering questions about its input. `asked` handles Precognition, live state at `{action URL}/form-state` and choices at `{action URL}/fields/{field}/options`. A precognitive request ends after validation. Resolve a relationship select through its own query and the related resource's policy and scope. Check the submitted choice with `validate.Choices`. At boot `modalProblems` catches a relationship whose model has no resource.

## Pages and props

Define the page's props in `internal/pages` using the contract definition's name without the `Props` suffix. Use `inertia.RenderPage` for typed pages and `pages.Render` when the page supplies names such as `widget:{name}` at render time (LG22). A field usually uses its `schema` type. For lazy, deferred, optional, once and live props, use `*inertia.Prop` with `omitzero`. Keep absence distinct from JSON null with `schema.Nullable[T]` where the contract permits both.

Don't repeat a shared prop in the page. It would replace the shared value. Registration encodes the fixed part of `panel`. The `share` function withholds the user until the panel admits them because error pages also receive shared props. Let props that read the same records share a `sync.OnceValues` function. A partial reload of a badge should never have to fetch the list.

Send drawings with the props that name icons. In `internal/icons`, `icons.Of` walks the properties named by the contract, `icons.Named` takes icons directly and `icons.Prop` builds `iconNodes` for the page. Independently loaded props need their own drawings. For rows, `recordIconNodes` combines cell icons with the states of the record's actions.

### Messages and toasts

Core and every official plugin ship complete English (`en`) and Vietnamese (`vi`) catalogs (D82). Change both translations together. Core defines keys and the fallback in `packages/core/lang/en.json` and supplies Vietnamese in `packages/core/lang/vi.json`.

CI copies both files to `go/internal/lang/` because the published module can only embed files inside it. Edit the core sources and leave the copies to CI. `go/internal/lang/lang.go` embeds each JSON file with `//go:embed`. `messages.New` loads `lang.English()` and `lang.Vietnamese()` before the panel applies host translations. It checks Vietnamese coverage against English. Vietnamese uses `.other` for every count, so a corresponding English `.one` needn't have its own Vietnamese key.

- Use `Locale("vi")` or offer Vietnamese with `Locales` without supplying a catalog. `Translations` adds a locale or overrides selected core messages. Unspecified keys retain their translation or fall back to English.
- Register application labels with `Catalog`. Cover English and the panel's configured locales. A plugin catalog needs English and can fall back to it for an omitted locale. `CatalogTranslations` lets the host supply or override messages for a registered catalog. Boot checks all keys in every locale a catalog supplies, even one absent from the panel's menu.
- Check the source catalogs in `TestTheVietnameseCatalogWordsEveryMessageOfHalogens` in `go/examples/demo/tests/panel/languages_test.go`. The Forge keeps application labels and overrides in its own catalogs. CI copies them from the Rust Forge.
- Send a toast with `halogen.NewNotification(title).Send(ctx)` and handle its error. Resolve the title in the request's locale. The collector flashes all notifications together under `toasts`.

### What a request answers once

Follow `schema_answer.go` through three stages.

1. Read the declaration from the booted resource. `userTables` computes the table that this viewer can use. Rows, counts, exports, actions, the HTTP API and MCP share that view. Capture request-dependent results, including labels, policies, field adjustments and actions, as data in `schemaAnswer`.
2. In `schemaProp`, collect any page-specific `schemaChanges`. `schemaKey` hashes the revision, answer, changes and broadcasting state through `onceKey`. A key must agree across instances of a deployment. Navigation and user menu keys likewise depend on content.
3. Build the schema inside the once prop when the browser lacks the key. Derive the icon drawings from that result. A callback run for the first time inside this step could give two viewers different schemas under the same key. Move the result into the answer before computing the key. Check `examples/demo/tests/panel/schema_keys_test.go` across personas and locales.

Keep policy reuse within the read that asked the question. `asksOnce` marks GET and HEAD requests. `decidedOnce` in `user_decisions.go` keys a decision by user, tenant, panel, policy or page, and ability. Inertia can share props before tenant identification, so obtain the page request with `pageOf` before asking a policy from shared props.

For record decisions, start a page read with `pg.reading()`. `pg.authorize` can then reuse the answer for that record and ability. Pass the record the page loaded to relation managers, sub-navigation and discussions. Writes ask again because a write can change the record or the facts behind a policy.

## The root view and the renderer

`views/app.html` uses `layout.Of` to paint the panel or login shell while the browser loads the bundle. Navigation groups supply their own `iconNodes`. Preload the locale module and the entry and initial page chunks from Vite's manifest through `Bundle.Preloads` in `internal/bundle`. `Bundle.Prefetches` supplies other pages. The import map lets asset modules share the panel's core, registry and framework.

`Renderer` embeds `laravel.Package`. Its `Bundle` returns a `RendererBundle` with the renderer ID, npm package, stylesheet, built assets, shared modules and generator stubs. `RendererBundle.Check` compares the schema version in `version.json` with the module's. The panel registers the renderer to serve `/vendor/halogen-<id>/`. Keep UI framework names in the renderer package and examples (D57). `npm run neutrality:check` enforces that boundary. Use `halogentest.AssertRendererConforms` for the embedded bundle.

There are three sources of assets. All use `bundle.File` for the response. See `conformance/http/assets/` for the shared expectations.

- **Renderer files.** `react.React` serves the embedded distribution. Use `bundle.Brotli` when the browser accepts Brotli and the build supplied a compressed copy. The route can gzip other files on demand.
- **Host files.** Route the theme, stylesheets and public asset modules with their chunks through `assets.ServePublic`. Cache the compressed result and serve the file as immutable at its content hash. Debug mode rereads files and `assets.CurrentURL` supplies the current hash.
- **Messages.** At boot `locale.go` encodes each merged catalog in deterministic key order as an ES module and uses `assets.Generate` to hash and compress it. `panel.catalogUrl` names `{panel}/lang/{locale}.js?id={hash}`. Serve that hash as immutable. With a missing or mismatched hash, return the current module with `no-cache` so a tab from another deployment can recover. Include the route on tenant domains.

### Pages rendered on the server

`Panel.SSR` opts into the application's Inertia rendering server when `INERTIA_SSR` is set. Laravel attempts rendering in the response's `Then` after the middleware returns. Decide whether a page stays in the browser before returning the response.

- `rootView` in `stack.go` calls `inertia.WithoutSSR` for panels without SSR.
- Guest and custom pages use `pages.RenderInBrowser` even on a panel with SSR.
- `views/app.html` paints the shell only when `.SSR` is false, including a failed server render.

The engine's `ServerRendering` returns an `ssr.Rendering` with the bundle's `ssr.js`, locale messages and version. `halogen:ssr` and the doctor use `internal/ssr` to write and compare the files in `bootstrap/ssr`.

### The development server

Keep `halogen:mcp` behind the `halogen_dev_mcp` build tag. The root package exposes panels to `internal/development` through hooks. Keep the development server's SDK imports in `console/mcp.go` and `internal/devmcp/stdio` so ordinary applications can omit the transport and embedded docs. `halogentest.NewDevMCP` exercises the tools directly.

Use `conformance/dev-mcp/server.json` for tool names, inputs and answers, `cases.json` for calls and `search.json` for docs search. Update both embedded copies of `server.json` when it changes. Use `internal/redaction` so an answer excludes the same private values as a schema snapshot.

### The panel's MCP server

A host opts into this server through `mcp.New()`. Isolate the SDK transport in `internal/mcpserver`. `internal/mcpwire` carries calls, answers and tasks between it and the panel. Follow a request through `mcp_*.go` to `tools.go`. Return an actionable refusal as a `toolError` from `tools_errors.go`. Keep names, schemas and error codes aligned with `docs/shared/ai-tools.md`. `halogentest.NewMCP` exercises the panel routes.

### The toolbox

A `toolbox` serves a `caller` with a user and an `ai.Grant`. Reuse `exposed*.go` for reads, `store` and `update` for writes and `actionRun` for actions. A tool has no independent query or write path.

Check the resource's `AI` access, credential scope, policy, tenant and record scope. Honor hidden fields on every read, including filters, aggregates and shared forms. A closed resource and a record outside the caller's scope both appear missing. The HTTP API has its own `API` exposure. The resource defaults to reads for AI and opens nothing to the API.

Ask for confirmation after the access checks. MCP confirms destructive calls and actions that require it. The assistant sets `asksEveryWrite` so every write becomes a proposal. For a bulk action include only records the user may act on. Recheck the frozen call at approval.

### The assistant and its screens

Configure `Panel.Assistant(assistant.New())`. Register the required conversation store with `Panel.Conversations`. `assistant.NewConversations` encrypts titles and messages. For saved queries, pass `assistant.NewScreens`'s result to `Panel.Screens`. A host provider implements `assistant.TextProvider`. The package supplies `NewAnthropic`, `NewOpenAI` and `NewOpenAICompatible`.

- **Provider selection.** `Provider` and `ProviderFunc` take precedence. `registerAI` reads `AI_PROVIDER` through `providers.FromEnv` in `internal/providers`. An unset value selects none. Without a provider in code, an invalid environment setting leaves the assistant off and the doctor reports the problem.
- **Runs.** `assistant_run.go` starts work with `web.Request.Background` under an `Origin` of kind `schema.ActivityOriginKindAssistant`. Writes identify the conversation. Allow one active run per conversation. Record completed parts and a one-second heartbeat on the answer row. `assistant_follow.go` can follow that row from another server. A user can stop the run across servers. A running answer silent for over 30 seconds reads as interrupted.
- **Limits.** A run has five minutes, at most eight calls per step and twenty per run. Run up to four reads concurrently. Apply `RateLimit` per user and panel. `DailyTokenBudget` counts the user's tokens across panels and tenants of the store from the start of the panel's day. `halogen:prune` applies `Retention` to conversations and keeps two days of token usage.
- **Proposals.** Finish a step that requests writes with proposals valid for one hour. `assistant_proposals.go` describes each write for the user. `assistant_approvals.go` takes an answer for every pending proposal once and reruns the approved calls through the toolbox.
- **Tools.** Keep the order stable for provider prompt caching. Append `show-screen` after the shared tools, `get-shared-context` when a message shares context and `suggest-edits` for a shared form. See `assistant_shared.go`, `assistant_suggestions.go` and `screens_show.go`. Put Halogen's instructions before the host's.
- **Browser.** `assistantProp` shares `panel.assistant` only where the viewer can use it, with a provider and any required tenant, outside impersonation. Mount `halogen.<panel>.assistant.conversations.*` through `reading(route)` so streams release the session lock. A call's screen page ages the flash like any full visit. Follow `docs/shared/assistant-protocol.md` for the wire.
- **Screens.** Store the query. `screens_resolve.go` runs each part as the viewer and reports faults at the part's path. Show `screens.part.unavailable` for an inaccessible saved part. Only the owner can edit a saved screen. `screensNavigation` groups pinned screens under one Screens item.
- **Tests.** `halogentest.FakeAssistant` scripts provider replies, `NewAssistant` sends messages and answers proposals, and `ResolveScreen` checks a screen without a conversation. Use `conformance/assistant/streams` for stream cases, `providers` under the same directory for each provider wire and `script.json` for The Forge's scripted questions.

### The asset version

The panel's Inertia version combines the bundle hash with the stylesheets, theme and asset modules. Follow `currentVersion` in `assetmodules.go` for changes to host files in debug mode.

## Queued work

Jobs, workflows and listeners lack the original request. Capture the panel, tenant, resource, parent or relation, user key, locale and time zone in `origin` in `origin.go`. `registeredPanel` looks up the panel in the application's registry. `restoreRequest` reconstructs the request and `admitAgain` checks access to the panel and tenant. A user can lose either between dispatch and execution.

Use `jobError` and `stepError` to stop retries for denials and missing records. Test a change in access between dispatch and execution through the framework's fakes.

## What a change is checked by

Use `testing-halogen` for the suites and CI commands. Choose the check by what a caller can observe.

- **Wire changes.** Start with `contract/README.md` and update `contract/v1` and both backend copies together. `halogentest` validates pages, partial reloads and JSON answers it reads against the contract.
- **Builder output.** Declare each corpus case by file in `halogentest/parity`. Derive expectations from the contract. Record an unsupported case and its phase in `conformance/parity/known-missing.json` and an intentional difference with its reason in `accepted.json`.
- **Shared behavior.** Add an HTTP case in `conformance/http`. The Forge runs cases with `HTTPCases.RunEach`. Its `known-missing.json` must name a real case and its phase. A listed case that passes fails the run.
- **Samples.** Shop's `examples/shop/tests/scenes` compares the docs' samples with `conformance/previews`. Keep those scenes frozen. Trace a mismatch to the builder or a contract change.
- **Host assertions.** Start with `AssertPanelBoots`, `AssertResourceBoots`, `AssertResourceSmoke`, `AssertTenantIsolation`, `ReadList`, `ReadFormPage` and `ReadRelationManager` in `halogentest`. Use `internal/testhook` for access beyond the public API. Ship queued work and broadcasts with assertions over Laravel's fakes (D35).
- **Rejected declarations.** Test compile-time restrictions with a failing host fixture and the expected diagnostic. For boot problems use a misconfigured panel beside the package and check the error text. Use `halogentest.NewFixtureRenderer()` when the test draws no page.

Use the `gofmt` matching `go.mod` for generic methods. `go/.golangci.yml` enables the standard linters, `errorlint` and `revive`. Start each exported name's doc comment with that name. Match errors with `errors.Is` or `errors.AsType`. The example modules share this configuration, with a `revive` exemption for `examples/shop/docs`.

## In the examples

Place a feature where the magazine needs it in The Forge. Update the [coverage map](../../../rust/examples/demo/README.md#coverage-map) with its declaration and tests in each edition. Use Go Shop for examples a docs page needs. Record a missing capability with its task and leave it out of the examples until the edition supports it.
