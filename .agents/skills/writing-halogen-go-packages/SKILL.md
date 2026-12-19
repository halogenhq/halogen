---
name: writing-halogen-go-packages
description: Writes and changes Halogen's Go module, halogenhq.dev/halogen in go/, a package of Laravel for Go. Covers where each concern lives (panel, resources, builders, accounts, tenancy, plugins, internal packages), what a host lists and what a panel registers, the registry of an application's panels, the boot problems, its middleware stack on app.Bare, routes and their names, accounts and the account flows, the sealed PanelResource and the record stores, builders over field pointers and the probe that resolves them, labels from catalogs, validation, writes, hooks, versions and transactions, uploads, the runs of actions, the toolbox that programs act through, the assistant with its runs, stream and conversations, its screens, typed page props and toasts, a schema's answer and its key, the rows' writer, the root view and the renderer's bundle, queued work, and what halogentest, the HTTP cases, builder parity and the preview scenes ask of a change. Use for any change under go/ outside the example applications' own domain.
---

# Writing Halogen's Go packages

The Go module `halogenhq.dev/halogen` and the Rust crates implement `contract/v1` and answer the same HTTP cases. Use the exported declarations for signatures. This guide locates the code behind them and the checks shared across packages.

Before you write against Laravel for Go, read its guide for the version that the module requires, then the source beside it, and cite the `file:line` that you rely on. `.agents/skills/writing-laravel-go-apps/scripts/docs-path.sh`, run in `go/`, prints the directory of the guides. `packages.md`, `routing.md`, `middleware.md`, `inertia.md`, `validation.md` and `database.md` matter most here. `roadmap/spike/s6-go-edition.md` records why the module has the shape that it has, and the LG rows of `roadmap/README.md` list what the framework lacks and how Halogen does without.

## Where a change goes

| Concern | Files |
|---|---|
| The panel and its settings | `panel.go`, `branding.go`, `sidebar.go`, `locale.go`, `icons.go`, `renderhook.go`, `panel_domain.go`, `panel_middleware.go`. `boot.go` gathers what keeps it from booting |
| Requests | `stack.go`, the middleware and the session's lock; `internal/panelsession`, which requests write the session; `routes.go`, every route; `share.go`, the shared props; `toasts.go`; `error_notifications.go`; `csp.go` |
| Accounts | `login.go`, `password_reset.go`, `email_verification.go`, `account_pages.go`, `auth_options.go`. What a host configures is package `accounts`, the flows themselves `internal/accountflows` |
| A resource | `resource.go`, its setters, policy and boot; `resource_*.go`, one file for each part; `resource_contract.go`, what the panel needs of it; `required_columns.go`; `store_resource.go` and `store.go`, records outside a model's table |
| What a request sees of it | `schema_answer.go`, the answer, the schema that it builds and its key; `record_decisions.go`, what the policy says of each record of a page; `user_decisions.go`, what it says of the user alone |
| Its pages | `pages.go` and `page_view.go`, with `projection.go` and `internal/wire`, which write the rows, `states.go`, `options.go`, `option_form.go`, `summaries.go`, `list_groups.go`, `lazy_tables.go`, `scroll.go`, `editable_columns.go` and `reorderings.go` |
| Its writes | `write.go`, what a writer hands over, `writes.go`, `children.go`, the related records of a has-many repeater, `precognition.go`, `upload.go`, `softdeletes.go`, `events.go` |
| Actions | `actions.go` places them, `run.go` runs one, for `action_runs.go` and `selection.go`, `queued.go` runs them from the queue, `resource_undo.go` undoes them |
| Relation managers | `relation_manager.go`, `relation_pages.go` |
| Pages of the panel's own | `schema_page.go`, `record_page.go`, `custom_page.go`, `dashboard.go`, `cluster.go` |
| Plugins and assets | `plugin*.go`, `assetmodules.go`, `renderer.go`, `custom_elements.go` |
| What the panels of one application share | `internal/registry`: the panels, their places, the plugins they installed and the stores they registered |
| Tenants | `tenancy*.go`, with package `tenancy` for what a host implements |
| The rest, a file each | Global search, the activity log, discussions, collaboration, notifications, saved views, exports, imports, broadcasting, the doctor |
| Programs that act as a user | `ai_access.go`, the panel's and the resources' settings and what keeps them from booting; `ai_server.go`, the routes and a request's credential; `ai_operations.go`, the scopes and the limits; `ai_account.go` and `oauth_consent.go`, with `internal/oauth`, the users' tokens and consents; `oauth_servers.go`, the URLs that an OAuth token is for, at the panel's URL and under each tenant; `exposed*.go`, the records, runs and schemas that both interfaces open; `api_*.go`, the HTTP API; `mcp_*.go`, the MCP server; `tools*.go`, the toolbox that the MCP server and the assistant call. What a host configures is packages `ai`, `api` and `mcp` |
| The assistant and its screens | `assistant_*.go`, the conversations, a run, its stream, its proposals and its own tools; `screens_*.go`, a screen's resolution, the saved screens and their sidebar item; `internal/providers`, the provider that the environment names. What a host configures is package `assistant`: its settings, its providers and the two stores |
| The development server | `development.go`, what a coding agent reads of a panel; `internal/development`, its types and the hook that hands them over; `internal/devmcp`, the tools and the docs search; `internal/devmcp/stdio`, the MCP SDK; `console/mcp.go`, the command |

The builders are `form`, `table`, `entries`, `action`, `widgets`, `export`, `imports` and `navigation`. None imports the root package. What a builder declares is bound to a type of `internal/bind`, which the root package reads, so the panel never imports a builder to know what it built. A builder names a wire value through `schema` (D71).

The stores that keep rows in the host's database are packages of their own, behind an interface of the root package: `activitylog`, `collaboration`, `databasenotifications`, `discussions`, `savedviews`. `console.New[U]()` is the package of the commands. It writes the stores' migrations and holds the generators, which write Go from `console/stubs` and a renderer's files from the stubs of its bundle. `console/stubs/plugin` has the files that a plugin's or a theme's repository has the same in both editions, byte for byte those of `rust/halogen/src/console/stubs/plugin`.

Code that two of these share goes to the `internal` package whose comment already describes it. Read the package comments with `go doc` before adding one.

## Names

The setter grammar is `.agents/skills/halogen-components/references/vocabulary.md`'s. In this module:

- A constructor is `NewX`, and a list of children is its variadic argument: `form.New(fields...)`, `halogen.NewRelationGroup(label, managers...)`.
- A host writes its user type once, in `halogen.For[U]()` (D77). A constructor whose value carries `U` and that can't infer it from an argument is a method of `Typed[U]`, beside its concept: `panels.NewResource[M]()`, `panels.NewDashboard[F](slug)`. One that infers it stays a function, as `NewPanel(id, ability)` and `NewPage(title, ability)`. A value that carries no `U`, such as a navigation item, has no type parameter, and its setters infer the user from the host's functions.
- A builder is a pointer whose setters return it. No functional options.
- `XFunc` takes a callback. One that does I/O or reads the request takes `ctx context.Context` first and returns an `error`. One that formats a record takes the record alone, and `QueryFunc` takes the query and the user.
- A hook that changes a value keeps Filament's name, `MutateBeforeSave`.
- Go has no overloading, so the setter owns the concept's name (`Slug(string)`), and what reads it back is named for what it returns (`Labels()`) or is a predicate. Nothing starts with `Get`.
- A wire enum is declared in `schema` alone, with its type's name in each constant: `schema.OperationEdit`, `schema.StatusSuccess`. `schema.Icon` constants are generated from the contract's Lucide names by `go generate ./schema`.
- A method takes type parameters where the caller names a model, a field or a label's kind: `Panel.Tenant[T]()`, `Resource.Version[V](func(p *M) *V)`, `ModelLabel[T i18n.Words](label T)`. A host writes `func(p *models.Product) *form.Form` with no interface of ours in its signature.
- Text that a user reads is `i18n.Words`, plain words or a catalog's `i18n.Label`. Take it with `messages.WordsOf` of `internal/messages`, which gives the words as they read at boot and the label that each request reads in its own locale. Keep both.

## The engine and its shells

Go compiles a generic type again in every package that names it. So a type that a host declares over its model or its user is a shell, whose one field, `engine`, points to a type without parameters that does the work: `Panel[U]` holds a `panel`, `Resource[M, U]` a `resource`, `RelationManager[O, R, U]` a `relationManager`, and each page, dashboard and source table its own. A request, a job, a boot check and the other resources see engines alone.

- **A shell only converts.** Its setter wraps the host's function and keeps it on the engine, and its getter calls the engine's. A loop, a query or a check belongs in the engine, where it compiles once.
- **What crosses has one form.** A user is an `auth.Authenticatable` that holds the `*U`, and a record an `any` that holds the `*M`. No user and no record are a plain nil. A query is a `rows.Rows`, a host's model a `rows.Model` and its users a `users.Users`.
- **`internal/rows` and `internal/users` convert,** with `As`, `Held` and `HeldAll`. The engine asserts no model's or user's type itself. A pointer that may be nil goes in through `Held`, since a nil `*M` in an `any` isn't nil.
- **A wrapped function keeps nil.** The engine reads a nil function as a setting that the host left out, so wrap with `hookOver`, `readOver`, `valueOver` and the others of `resource_hooks.go`, which return nil for nil, and keep the result in a field of a function type, never in an `any`.
- **The host's types stay checked.** An unexported method that takes the shell's `*Panel[U]` seals what a panel lists, so a resource of another user type doesn't compile. What only the boot can compare, such as a filter's model with its resource's, compares `reflect.Type`s kept at declaration. An item that carries no `U` records the user types of its functions in a `users.Taken`, and whoever binds the item calls `Check` and names the item and the panel before the message. An item that a request builds is checked by that request, and `users.As` fails on a user of another type, so a check that was missed never opens anything.

## Fields and the probe

A resource hands its form, table and infolist functions a probe, a zero value of the model. A builder takes a pointer into it, `form.NewTextInput(&p.Name)`, so the compiler checks the field. `bind.Probe.Resolve` matches the pointer's address and type against `db.Fields`, the framework's own reading of the model's columns, which follows the `db` tags. A repeater's item and a block have a probe over their own struct, and an action's modal one over its input.

`bind.ProbeOf(record)` resolves pointers into a real record, which is how `form.FormData` reads and sets by field.

## Boot

A host lists `console.New[models.User]()` and its panels in `laravel.Options.Packages`, and nothing else, in any order.

`NewPanel("admin", policies.ViewPanel)` takes the panel's ID and the policy function that lets its users in. Laravel for Go may call a package's `Register` more than once, as `laravel.Migrations` does, so every call must leave the same panel. `Register` runs `Check`, then registers the renderer and the stores, installs plugins, and adds assets, views, listeners, the schedule and the routes.

- **What a panel brings goes through `app.Packages`.** Laravel registers one package of each type, and the application's own value wins over a panel's. So a renderer, a store and any part that two panels may share is a `laravel.Package`, with no state of its own.
- **What the panels share is in the registry.** `registry.For(app)` gives a `Register` the application's `registry.Panels`, a `laravel.Builder`, and `registry.From(ctx)` gives it to a command, a job and a handler. Never keep a panel, a mount or a plugin in a package variable: a process can hold several applications, as a test binary does.
- **One store of a type.** `registry.Panels.Keep` compares the store that a panel brings with the one registered before, by value, and refuses a different one with both owners named.
- **A plugin installs once** for its ID, with the first panel's value (`registry.Panels.Install`). Its `Install` takes the registrar that a package's `Register` takes, so it can add a package of its own with `app.Packages`.
- **Nothing panics.** A builder keeps its problems and returns them when it binds. `Check` joins those of every resource, page, plugin and setting with `errors.Join`, so a host reads the whole list at once.
- **A problem names its place and its fix**, with the code to write: `its policy leaves out Delete: set each to the application's ability, such as Delete: policies.DeletePost, ...`.
- **A setter that can judge its argument** records the problem with `p.checks.problem`. A setter of one value also calls `p.checks.sets("X")`, which refuses a plugin that would replace the host's value or another plugin's. A setter that loosens the panel's security or sends its data out, such as `Assistant`, also calls `p.checks.hostOnly("X")`, which refuses any plugin.
- **An operation is never open by omission.** A model's resource needs `ViewAny`, `Create`, `Update` and `Delete` in its `Policy`. `View` falls back to `Update`. A reorderable table needs `Reorder`.
- **A create can't leave a required column out.** `required_columns.go` reads each column that isn't a pointer, the key, a timestamp or tagged `db:",default"`, and asks for a field that always fills it.

A resource that fails to boot is skipped by the checks that need it, so a test of one problem gives the rest of the panel a valid configuration.

## The stack and the routes

The panel registers with `app.Bare` and composes its own stack, never the host's web group, whose Inertia middleware would disagree with the panel's on the asset version and answer every visit with a 409.

1. Compression (`internal/compression`), outermost, so that it takes what every other layer wrote: gzip for documents and JSON, and nothing for an image, a font, a CSV download or an event stream. A streamed response writes straight to the connection, past it.
2. The `Content-Security-Policy` header.
3. The application's own `EncryptCookies` and `StartSession`, with `panelsession.Write` between them, which runs one write of a session at a time under the session's lock (D38). `Registrar.Middleware` hands the panel the application's `*laravel.Middleware`, whose `Web` it reads once the router asks for the routes, after the application's own changes. The framework has no public accessor for them (LG1).
4. `auth.Session`, with the `RememberFor` of the application's own in `app.Web`, and `panelsession.Ended`, which answers a write or a request that only reads the session with a `401` when nobody is logged in, so that the renderer can keep an unsaved form. It stands outside Inertia, whose error page would replace the form, and before the CSRF check, which an ended session fails. Then the locale, `recordRememberedLogin`, which dispatches `LoggedIn` for a user whom a remember cookie brought back, the panel's `inertia.Middleware` with its root view, shared props, version and error page, the panel on the context, the toasts' collector and the account flows' scope.
5. The application's `ValidateCSRFToken`, inside Inertia, so that an expired page goes back with a toast. Last, the panel's `Middleware`.

The panel's ability runs once per request and user, the first time that the route or a shared prop asks (`authorizeAccess`).

Then `routes.go` groups the routes by guard: guests', signed in, and those of a member, who passed the panel's ability, the second factor and the verified email. With tenants, the resources and pages sit under the group that identifies the tenant.

- A route that only reads the session registers through `reading(route)`: a read that answers JSON, an upload, a channel's authorization, the assistant's conversations. A partial reload without `X-Halogen-Save-Session` and a Precognition request read on any route. The renderer sends the header with a write and with a visit that the user starts on the page, such as a filter's. A whole page writes, since it ages the flash. `panelsession.Start` saves nothing for a read, so it takes no toast and doesn't extend the session, and a handler that writes the session in one fails the request in tests and under `APP_DEBUG`. Code that may run in both asks `halogen.IsSessionReadOnly`.
- A route whose handler validates a form registers through `precognitive(route)`. It marks the route for Laravel's Precognition, allows 60 checks a minute and reads the fields that the request names. The handler answers such a request through `precognitionResponse`, and any other route of the panel answers it with a 400. A host marks its own endpoints with Laravel's `.Precognitive()`.
- A route that a guest uses registers through `open`, which leaves `panelsession.Ended` out: the login, the password reset, the second factor's challenge, the language, an extension's own. Under any other router a guest's write gets the `401`. The lists that `GuestAccess` opens go through `Ended.Opens`.
- A route is named `halogen.<panel>.<slug>.<verb>` and composed with `Prefix` and `Name`. `routeParams` adds the tenant to a URL that you build.
- The router refuses two patterns that are equally specific. Where `{record}/{child}` meets a fixed segment, the segment is a parameter that `routing.In` keeps to its value, as the option forms' routes do. A record's reads sit under its key, so no record's key can hide one.
- A handler that a nested resource or a relation manager shares reads its pages through `pages.resolve(r)`.

## Accounts

`accounts` holds what a host sets, implements and reads: `NewRegistration`, `NewMultiFactorAuthentication`, `NewProvider`, the interfaces of its user such as `HasSocialLogin[U]`, and the events. `internal/accountflows` runs the flows, over values that the panel's setters hand it. `internal/accountsession` is what both know of the session, and what `halogentest` seeds.

`Panel.SocialLogin(providers...)` takes providers alone: its type parameter asks the user type for `accounts.HasSocialLogin[U]`, so a panel over any other fails to compile. Prefer a constraint over a boot problem wherever one can say it.

Every way in ends at the same checks: the panel's ability, then the second factor. A flow that adds a way in goes through them, dispatches its security event and takes its limit from a `rate.Limit`.

- **Laravel's events** fire beside Halogen's, each once. `auth.Login` dispatches its own, and the flow the rest: `auth.AttemptingLogin`, `auth.LoginFailed`, `auth.LoginThrottled` and `auth.Registered`. An impersonation logs in under `event.Muted`, since nobody logged in.
- **`accountflows.LoginKey`** folds case and accents in every limit's key made of a login, as Laravel's throttle does.
- **A check that can be wrong** counts before it runs, with `rate.Attempt`, or takes turns under a `cache.Lock` when only a wrong answer counts. A check, then a hit, lets requests sent at once outrun the limit.
- **A reset** takes an email address whatever `LoginField` is. A user whom the panel denies ends the link's callback with an error, so that Laravel forgets the token and dispatches no `auth.PasswordResetLinkSent`.
- **A social login** passes its client with the panel's callback in `social.Options`, so two panels can offer one provider.

## Resources

`Panel.Resources` takes `PanelResource[U]`, which only `Typed[U].NewResource[M]` and `NewStoreResource` return, in `resource_contract.go`. It gives the panel the resource's engine, so what the panel needs of a resource can change freely.

A resource over records outside a table takes a `TableSource` and a key. What its store implements decides its pages: `StoreFinder`, `StoreCreator`, `StoreUpdater`, `StoreDeleter`, `StoreVersioner`. The panel refuses to boot a page that the store can't serve.

- **Every read stays in scope.** `scope(ctx)` narrows the query to the request's tenant, then by the resource's `QueryFunc`. Outside a tenant, a resource that tenants own has no records. Never query a model past it.
- **Rows are projected** to the route key, the title and what the table or the form shows. A field that the user may not see is absent from the props, not hidden by the browser. A list's row is written by `internal/wire`'s `Writer`, which encodes the record once with the json package, keeps the members it is asked for in one pass of a `jsontext.Decoder`, and writes an integer past 2^53 - 1 as its text. The json package alone decides what a field's tag, embedding or marshaler means: never read a model's fields by reflection to build its JSON.
- **SQL that differs by engine** goes through `internal/dialect` with the connection's dialect. The module imports no driver.

## Validation and writes

A write is a value (`write.go`): the form's values as JSON by field, the version that the writer read, and a kind. A page, a section, a cell, a program, an import's row, an undo and Replicate each build one, and hand it to the resource's `store` or `update`. The kind alone decides what sets one apart, such as whether an update writes only the fields that it holds, so a rule of one writer is a method of `writeKind` and never a key on the context or a request built for the purpose. A page's door reads its values with `sentWrite`, and a program's from the body that it was sent, so that a number keeps every digit.

`validate.Check` is the one validation, of a resource's form and of one that writes no model: an action's modal, a schema page's, a guest page's. Each field cleans its value, the abilities and the expressions say which fields submit, and those pass their rules over a scratch struct of the fields' types, then their choices. The framework binds and validates a request's body alone, so `requestOf`, in that package, builds the one request that it needs. `validate.Query` does the same for the values of a query string. The write copies the validated fields to the record and nothing else, so a column that no field shows never changes.

A create validates, stores the files, fills what `FillOnCreateFunc` sets, then runs `MutateBeforeCreate`, `BeforeCreate`, the insert or `CreateRecordFunc`, the links, the related records, `AfterCreate` and the event. A save checks `FormLockedFunc`, validates and stores the files, then runs `MutateBeforeSave`, `BeforeSave`, the links, the update or `SaveRecordFunc`, the related records, `AfterSave` and the event. A delete runs `BeforeDelete`, the delete or `DeleteRecordFunc`, `AfterDelete` and the event, wherever it starts. An error from a hook stops the write, and a precognitive request stops before any of them.

- `FormData.Set` reaches only a column that a field of the form writes.
- A form of `FormWithExtra` binds its extra fields through a second probe (`Probe.WithExtra`), with the column of their JSON name and `Extra` set. `written` keeps their values apart from the record's, and `written.hooked` puts them on the context of the hooks, where `form.Extra` reads them. Whatever walks a form's inputs to read or write the record skips them.
- A save that carries a version, or whose form may lock, opens a transaction, reads the record again with its row locked, authorizes it again, and compares the version: the `Version` column, or `updated_at`, or a hash of the edit record. The version of a form with a has-many repeater covers the related records, which it reads and locks with the record. An overtaken save returns a `*conflictError` and writes nothing. No error type of Halogen's is exported, since no application's code gets one back: each door of the panel turns it into its own answer.
- Files end as the write does. A create or save with file fields runs in `db.Transaction` whatever the panel sets. `stored.Hold(ctx)` marks where the write may name the files, and `defer func() { stored.Settle(ctx, err) }()` ends them by the transaction's outcome once the request finishes: a commit deletes the uploads and the replaced files, a rollback the copies, and an unknown outcome keeps them all. Outside a transaction, a write that fails after `Hold` keeps them all too.
- A write's event goes through `dispatchWrite`. Outside a transaction the record is saved already, so a listener's error is reported and the write answers as saved, as `db.Transaction` does for a listener that fails after its commit.
- A relation manager's writes are its own: its form, rules, hooks and toasts, never the related resource's. A rule that both must keep goes in both.

## Uploads

Every upload goes to the panel's `uploads` route, which finds the field that the request names, in a resource's form, a page's form or an action's modal on either, checks that the user may write it and applies its rules. It answers a token for the file, which waits a day in the user's directory of `halogen-tmp` on the panel's files disk. `upload.StoreForm` takes a form's tokens when it saves. A place that takes files for the first time needs both halves: the lookup in `uploadTarget` and its `StoreForm`.

The files disk must be private, and `Register` refuses one that the configuration shows to be public.

## Actions

An action is a host's type whose methods declare it (`Definition`, `Authorize`, `Handle`), listed with the constructor of its kind. Its setters there change how it shows in that place.

- A run is a value too (`run.go`): the action, the modal's values, the versions that the user saw and the session of its uploads. `runAction` runs one on a record, `runOnKeys` on a selection and `runAlone` on none. A page, a program, a queued job and a download's link all end there, so a rule of a run goes in one of the three.
- A run authorizes before it answers anything, and a precognitive request stops once the input is valid.
- `RequiresVersion` runs on the record read again with its row locked. Each record of a bulk run has a transaction of its own, and `Atomic` gives the whole run one.
- An all-matching selection is counted in the list's scope, to one past `MaxSelectableRecords`.
- A resource action and a page action lock nothing, so their `Handle` opens a transaction when its writes need one.
- A request that asks about the input alone, by Precognition, for a live field at `{action URL}/form-state` or for a select's options at `{action URL}/fields/{field}/options`, reaches the run's own handler, which answers it through `asked` once the run is authorized.
- A modal's select has options of its own, under its own query and the related resource's policy and scope. `validate.Choices` checks the choice at the run, and the panel refuses a relationship select of a model that it has no resource of (`modalProblems`).

## Pages and props

A page's props are a type of `internal/pages`, named after the contract's definition and rendered with `inertia.RenderPage`, or with `pages.Render` when some names are known only as the page renders, such as `widget:{name}` (LG22). A field is a type of `schema`, or an `*inertia.Prop` with `omitzero` where the prop is lazy, deferred, optional, once or live. It never repeats a shared prop, which it would replace.

A prop that names icons carries their drawings, as `contract/README.md` says: `icons.Of(values...)` of `internal/icons` finds them by the contract's names of properties, `icons.Named` takes the icons themselves, and `icons.Prop` makes the page's `iconNodes`. A prop that loads by itself fills a map of its own, and `recordIconNodes` reads only the columns whose functions may name an icon and the states of the record actions.

Props that read the same rows share one `sync.OnceValues`, so a partial reload of a badge reads no record. A once prop's key is a hash, never a value of the process, so that every instance of a deploy agrees on it: of the contents for the navigation and the user menu, and of what decides them for a schema. The shared `panel` prop's fixed part is encoded as the panel registers. `share` leaves the user out until the panel admits them, since an error page shares the same props.

### Messages and toasts

Send a toast with `halogen.NewNotification(title).Send(ctx)`. The collector flashes the request's list as `toasts`. Resolve the title in the request's locale.

Core and every official plugin ship complete English (`en`) and Vietnamese (`vi`) messages (D82). Keep the translations together when changing a message. Core's `packages/core/lang/en.json` defines the keys and the fallback. CI writes `go/internal/lang/en.json` and copies the Rust Forge's catalogs to the Go Forge. The test in `go/examples/demo/tests/panel/languages_test.go` checks Vietnamese against core's keys.

A host adds another locale through its own catalog with `Translations`. Register its application labels with `Catalog`. The boot check (#821) covers every locale each catalog supplies, including a plugin locale that the panel doesn't offer.

### What a request answers once

`schema_answer.go` keeps a resource's declaration apart from what a request may see of it:

- **The answer** asks the policies and runs each function that takes a context, once per request and viewer. `userTables` gives the table as its viewer sees it, which the rows, the counts, the exports, the actions, the HTTP API and MCP read. `schemaAnswer` is that and the labels, the actions, the form and what the adjustments did, as data.
- **The schema** is built from the declaration and an answer, inside the once prop, so only for a browser that lacks the key. The key hashes the canonical JSON of the answer over the declaration's `revision`.

Whatever shapes the schema is in the declaration or in the answer. A function that ran while the schema is built would show one user's schema to another under the same key. When an input has no value that names it, put its output in the answer. The Forge's `tests/panel/schema_keys_test.go` proves the rule over the personas and the locales.

A `GET` or `HEAD` asks what a policy or a page says of the user alone once: `decidedOnce` (`user_decisions.go`) keeps the answer by user, tenant, panel, policy or page, and ability. `asksOnce` marks the request's context, for the panel's pages and the HTTP API. A write has no mark and asks each time, since a policy may count what the write changed. Inertia shares its props before the route identifies the tenant, so a shared prop that asks a policy goes through `pageOf`, which gives it the page's own request.

A page starts with `pg.reading()`, after which `pg.authorize` asks the policy once about each record and ability. The page's props take the record that the page found, and none finds it again: the relation managers, the sub-navigation, the discussion. A write runs on pages without a reading and asks each time, since its record may have changed.

## The root view and the renderer

`views/app.html` paints the panel's layout, or the login card, before the bundle runs, from the props that `layout.Of` reads, with the navigation's icons drawn from the `iconNodes` of its groups. It preloads the module of the page's messages, then the chunks of the entry and of the first page from Vite's manifest (`Bundle.Preloads` in `internal/bundle`), prefetches those of the panel's other pages (`Bundle.Prefetches`), and writes the import map that gives every asset module the panel's one core, registry and framework.

A `Renderer` returns its `RendererBundle`: an ID, its npm package, its built files and the stubs of the generators. `Check` refuses a bundle built for another schema version, which `version.json` records. It is a `laravel.Package`, which the panel registers and which serves the files under `/vendor/halogen-<id>/`. `react.React` does so on a route of its own: a browser that accepts Brotli gets the copy that the build wrote beside a file (`bundle.Brotli`), and any other file is compressed with gzip on the request. Nothing in the module outside `react` and the examples names a UI framework, which `npm run neutrality:check` holds.

The host's files that the panel's pages load from the public directory get routes too (`assets.ServePublic`): the theme, the stylesheets, and a public asset module with its chunks. The framework would serve them uncompressed and with no `Cache-Control`. Each is compressed with gzip once, and immutable at its content hash, or at its own name when that holds one. In debug mode a file is read again, and `assets.CurrentURL` gives the page its hash of the moment.

A locale's messages are an asset that no file holds (`assets.Generated`): `export default` and the messages as JSON, sorted by key, with the application's `Translations` over Halogen's. It is built, hashed and compressed once, and `panel.catalogUrl` names it as `{panel}/lang/{locale}.js?id={hash}`, where it is immutable. Another `?id=`, or none, gets the current messages with `no-cache`, which is what a tab of an older deploy asks for. A tenant domain has the route too.

All three answer through `bundle.File`, and `conformance/http/assets/` holds what both editions answer.

### Pages rendered on the server

`Panel.SSR` sends the panel's pages to the application's SSR server where `INERTIA_SSR` is set. The framework asks it inside a response's `Then`, after the panel's middleware has returned, so what stays in the browser says so before the page renders:

- **A panel without `SSR`** calls `inertia.WithoutSSR` in `rootView` (`stack.go`), on every request.
- **A guest page and a custom page** render with `pages.RenderInBrowser`, whatever the panel asks.
- **`views/app.html`** paints its shell only where `.SSR` is false, which a failed render leaves it.

`internal/ssr` writes and compares the files of `bootstrap/ssr`, for `halogen:ssr` and for the doctor. The engine's `ServerRendering` gives both what one panel needs, an `ssr.Rendering`: the bundle's `ssr.js`, each locale's messages and the version.

### The development server

`halogen:mcp` has the build tag `halogen_dev_mcp`, so an application links neither the MCP SDK nor the embedded docs without it:

- Of the server, only `console/mcp.go` and `internal/devmcp/stdio` import the SDK. The test kit's `NewDevMCP` calls the tools without it.
- The root package imports `internal/development` alone, and hands it the panels through its hooks.
- The tools' names, schemas and messages are `conformance/dev-mcp`'s, the same in Rust.
- `internal/redaction` takes out of an answer what it takes out of a schema snapshot.

### The panel's MCP server

An application links the SDK for its panel's server once it imports package `mcp`, whose `New` hands the panel `internal/mcpserver`:

- `internal/mcpserver` is the transport and the only code of the server that imports the SDK. `internal/mcpwire` is what passes between it and the panel: a call, its answers and a task.
- Its tools are the toolbox's (`tools.go`), which `mcp_*.go` serves.
- A refusal that the client's model can act on is a `toolError` (`tools_errors.go`), and the tools' names, schemas and codes are `docs/shared/ai-tools.md`'s, the same in Rust.
- `halogentest.NewMCP` calls the server through the panel's routes.

### The toolbox

`toolbox` (`tools.go`) is the panel's tools for one `caller`: the user that a credential names and its `ai.Grant`. The MCP server and the assistant call the same tools, each a door into the panel's own reads, writes and actions:

- A tool reads through `exposed*.go` and writes through the resource's own `store` and `update`. It runs an action as an `actionRun`, as they do. It checks the resource's `AI` access, the grant's scope and the policy before either, and holds no query or write of its own.
- A closed resource and a record outside the user's scope are "not found" alike, so neither shows.
- The caller confirms a write past the resource's gates, so a call that the user refuses spends nothing. An MCP client confirms what destroys what it runs on. The assistant's toolbox has `asksEveryWrite`, so every write becomes a proposal, and a bulk action's names only the records that the user may run it on.

### The assistant and its screens

`Panel.Assistant(assistant.New())` turns it on, `Panel.Conversations(assistant.NewConversations("halogen_conversations"))` keeps its conversations, and `Panel.Screens(assistant.NewScreens("halogen_screens"))` the saved screens. Package `assistant` is what a host sets: its settings, the `TextProvider` that a host's own provider implements, Anthropic's, OpenAI's and a compatible endpoint's, and the two stores. The conversations' store encrypts its titles and messages with the application's key, and the screens' store keeps a screen's queries, never data.

- **The provider.** `Provider` and `ProviderFunc` set it in code. Without either, `registerAI` reads the one that `AI_PROVIDER` names through `internal/providers`, under the names that Laravel's AI SDK reads, and one named without its key or model stops the boot. An unset `AI_PROVIDER` keeps the assistant off.
- **A run outlives its request.** `assistant_run.go` hands it to `web.Request.Background` under an `Origin` of kind `schema.ActivityOriginKindAssistant`, so every write names its conversation. The answer's row is its log, written as each part ends and once a second. Another request on any server follows the row once a second (`assistant_follow.go`), and a stop turns it stopped from any server. A row that nothing wrote for 30 seconds reads as interrupted.
- **One run at a time,** 5 minutes at most, 8 calls a step and 20 a run, with four reads of a step at once. Every write ends the step as a proposal, which lives an hour and which `assistant_proposals.go` words for the user, and `assistant_approvals.go` runs each approved call through the toolbox, whose checks run again. An approval answers every proposal that waits, once.
- **The limits** are the user's: `RateLimit` per panel, and `DailyTokenBudget` over the tokens that their steps spent in every panel and tenant of the store, from the start of the panel's day. `halogen:prune` deletes the conversations past `Retention`, and the tokens after two days.
- **Its own tools** (`assistant_shared.go`, `assistant_suggestions.go`, `screens_show.go`) come after the toolbox's, in a fixed order, so a provider's prompt cache holds them. `show-screen` is always there, `get-shared-context` when the message shares something, and `suggest-edits` when it shares a form. Halogen's instructions come before the host's.
- **What the browser reads.** `assistantProp` shares `panel.assistant` with a user whom the assistant admits, while a provider serves it, under a tenant in a panel with tenants, and never under impersonation. The conversations' routes go through `reading(route)`, since a run's stream lasts, and are named `halogen.<panel>.assistant.conversations.*`. A call's screen page is the exception, since a page ages the flash. `docs/shared/assistant-protocol.md` is their wire.
- **What both editions answer the same.** `conformance/assistant/streams` holds the runs that both stream the same, `conformance/assistant/providers` each wire's requests and answers with the limits that every wire holds to, and `conformance/assistant/script.json` the questions that The Forge's scripted provider answers.
- **A screen is a query, never data.** `screens_resolve.go` reads each part as its viewer through the toolbox's reads, so a shared screen never shows what the viewer may not read. Its faults carry each part's path, and a saved screen's part that its viewer can't read shows `screens.part.unavailable`. Only its owner changes a saved screen (`screens_saved.go`), and `screensNavigation` adds one Screens item with the pinned ones under it.
- **Tests.** `halogentest.FakeAssistant` scripts the provider's answers, `NewAssistant` sends a user's messages and answers their proposals, and `ResolveScreen` resolves a screen with no conversation, as Rust's `resolve_screen`.

### The asset version

The panel's Inertia version is a hash of the bundle, its stylesheets, its theme and its asset modules.

## Queued work

A job, a workflow or a listener has no request. `origin` in `origin.go` is what it carries: the panel, the tenant, the resource with its parent or relation, the user's key, the locale and the time zone. `registeredPanel` finds the panel by its ID in the application's registry. `restoreRequest` builds a request from it, and `admitAgain` asks the panel and the tenant about the user again, since they may have lost either. `jobError` and `stepError` stop the retries of a denial and of a missing record.

## What a change is checked by

`testing-halogen` has every suite and its command. For this module:

- **The contract.** `halogentest` checks each page, partial reload and JSON answer that a test reads. A change of the wire starts in `contract/README.md`.
- **Builder parity.** `halogentest/parity` holds a declaration for each file of the corpus, keyed by the file. One that Go can't build yet is in `conformance/parity/known-missing.json` with its phase. A difference kept on purpose is in `accepted.json` with its reason.
- **HTTP cases.** What a panel must answer in both languages is a case, which The Forge runs with `HTTPCases.RunEach`. A case that it can't pass is in its `known-missing.json` with its task, and fails the run once it passes.
- **Scenes.** Go Shop's `tests/scenes` compares the docs' samples with `conformance/previews`, which nothing writes. If a builder's output differs, the builder is wrong, or the contract changed.
- **A host's tests.** A feature that a host can misuse or must prove gets an assertion in `halogentest`, named as Filament names it. `AssertPanelBoots`, `AssertResourceBoots`, `AssertResourceSmoke`, `AssertTenantIsolation`, `ReadList`, `ReadFormPage` and `ReadRelationManager` come first. What a kit must read of a panel past its public API goes through `internal/testhook`. Queued work and broadcasts ship with an assertion over the framework's fake (D35).
- **Boot problems** are tested beside the code, with a misconfigured panel and the text of its error. A module test that draws no page uses `halogentest.NewFixtureRenderer()`.

The linters are the standard set with `errorlint` and `revive` (`go/.golangci.yml`): every exported name has a comment that starts with it, and an error is matched with `errors.Is` or `errors.AsType`. The four modules share the file, and `examples/shop/docs` is exempt from `revive`. Format with the `gofmt` of the Go version in `go.mod`, since an older one refuses generic methods.

## In the examples

A feature lands in The Forge where the [coverage map](../../../rust/examples/demo/README.md#coverage-map) puts it, and in Go Shop only when a page of the docs needs it. What the Go edition can't do yet stays out of both, recorded with its task.
