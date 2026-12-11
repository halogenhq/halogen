---
name: writing-halogen-go-packages
description: Writes Halogen's Go module, halogenhq.dev/halogen in go/, as a Laravel for Go package — the panel (`Panel[U]`) registered with `Registrar.Bare` and its own middleware stack (the application's session values, `auth.Session`, one `inertia.Middleware` per panel, toasts on the context), route names `halogen.<panel>.<slug>.<verb>`, resources (`Resource[M, U]`, `Policy[M, U]`) and the capability interfaces of P67's traits, builders in Go's spelling (`NewX` constructors, pointer-receiver chaining, generic constructors over probe fields, setters by T69.14's grammar), the probe resolved to columns through `db.Fields` with problems joined by `errors.Join` at `Register`, validation through `validation.FieldRules` and `ValidateInto`, the naming rule, the renderer packages (`go/react`) and their assets, Go's builder parity (`go/halogentest/parity`) and Go Shop (`go/examples/shop`) with its smoke runner — with APIs verified against go.laravel.com v0.3.x. Use when editing go/*.go, go/form, go/table, go/internal, go/views, go/halogentest or go/examples/shop, adding a Go builder or package feature, or when a Laravel for Go API behaves unexpectedly.
---

# Writing Halogen's Go packages

Halogen's Go edition is the module `halogenhq.dev/halogen` in `go/`, a Laravel for Go package that a host lists in `laravel.Options.Packages`. It emits the same schema and props as the Rust crates, described by `contract/v1`, and answers the same HTTP cases. This skill covers its package side: the panel, its routes and middleware, the resources and their capability interfaces, the builders, the probe, validation, toasts, the renderer packages, Go's parity and Go Shop. What the Go spike learned, and why each shape is the way it is, is in `roadmap/spike/s6-go-edition.md`; read it before changing a shape it records.

Start from Laravel for Go's own guides, `packages.md`, `routing.md`, `middleware.md`, `inertia.md`, `authorization.md`, `validation.md`, `models.md`, `queries.md`, `pagination.md`, `sessions.md` and `testing.md`, in the `docs/` directory of the version the module requires: `go list -m -f '{{.Dir}}' go.laravel.com`, run in `go/`, prints it, under `~/go/pkg/mod/go.laravel.com@<version>/`. Where they are silent, read the source beside them and cite the `file:line` you rely on. Never take an API from memory.

## Layout

| Path | Contents |
|---|---|
| `go/*.go` | Package `halogen`: `Panel[U]`, `Resource[M, U]`, `Policy[M, U]`, the capability interfaces (`capabilities.go`), the naming rule (`names.go`), the stack (`stack.go`), the routes (`routes.go`), the resource pages (`pages.go`), the shared props (`share.go`), toasts (`toasts.go`), the `Renderer` interface (`renderer.go`) and the shared enums, which alias the schema's (`halogen.go`) |
| `go/views` | The panel's root view, embedded and registered under the views namespace `halogen-<panel>` |
| `go/form`, `go/table` | The builders of a resource's form and table, one file per builder |
| `go/internal/bind` | The probe (`Probe`, `Resolve`) and the bound form and table that package `halogen` reads, so that `halogen` imports neither `form` nor `table` |
| `go/internal/grid` | A grid's columns by container size, as Rust's `Columns::from` gives them |
| `go/schema` | The contract's types on `encoding/json/v2` |
| `go/react` | The React renderer: a package that registers its embedded bundle's assets |
| `go/lang` | The `en` catalog, embedded |
| `go/halogentest` | The test kit: contract checks, and Go's builder parity in `parity/` |
| `go/examples/shop` | Go Shop, a nested module with `replace halogenhq.dev/halogen => ../..` |

The packages mirror Rust's modules, each a short lowercase word: `halogen`, `form`, `table`, and later `entries`, `action`, `widgets`, `export` and `imports` (since `import` is a keyword). Go commands run in `go/` and in `go/examples/shop`: `go vet ./...`, `go build ./...` and `go test ./...`, with `DATABASE_URL` naming a PostgreSQL database for Go Shop's tests on Postgres and none for SQLite in memory. Format with the toolchain that `go 1.27` selects (`go fmt ./...`): an older `gofmt` rejects generic methods.

## Spelling

- **Constructors are `NewX`** in the builder's package, and the type keeps the concept's name: `form.NewTextInput(&p.Name)` returns a `*form.TextInput`, `halogen.NewPanel` a `*halogen.Panel[U]`. A list of children is the constructor's variadic argument (`form.New(components...)`, `table.New(columns...)`).
- **Builders chain through pointer receivers** that return the same pointer, as `routing.Router` and `schema.Column` do. No functional options.
- **Setters follow T69.14's grammar** (`.agents/skills/halogen-components/references/vocabulary.md`): `X(value)`, `X()` for a flag, `WithoutX()`, `XOn(operations...)`, `XWhen(expression)`, `XFunc(callback)`, `XFor(ability)` and `XFrom(size)`. No setter takes a `bool`. A callback that does I/O or reads the request takes `ctx context.Context` first and returns an `error`; a formatter over the record takes neither.
- **Go has no overloading**, so a builder's setter owns a concept's name (`Resource.Slug(string)`), and an interface reads the value through a method named for what it returns (`Labels()`, `NavigationItem(base)`). Nothing starts with `Get`.
- **Enum constants carry their type's name** (`halogen.OperationEdit`, `halogen.StatusSuccess`); an enum that the contract defines is an alias of the schema's type (`type Operation = schema.Operation`), so the builders and the schema share one type. Initialisms keep one case: `URL`, `ID`, `SKU`, `HTTPLogEntry`.
- **Generic methods** (Go 1.27) take a function whose result type the caller names: `Resource.Form[F FormSchema](build func(p *M) F)`, so a host writes `func(p *models.Product) *form.Form` with no interface in its signature.
- **A resource names its type parameters**, `halogen.NewResource[models.Product, models.User]()`, since Go infers type parameters from arguments alone.

## The probe and boot errors

A field is a pointer into the probe, a `new(M)` that the resource hands its form and table functions, typed by a generic constructor (`NewTextInput[V Scalar](field *V)`). `bind.Resolve` matches the pointer's address and type against `db.Fields(reflect.TypeFor[M]())`, Laravel for Go's own reading of a model's columns, which honours `db:"name"` and `db:"-"`; the ID column comes from `model.KeyField`, the route key from the model's `RouteKeyName() string`.

Nothing panics at boot. A builder returns its problems, the resource joins them in `Boot`, and `Panel.Register` returns every panel's and resource's problems with `errors.Join`, so the application fails to start with the whole list. A problem says what is wrong and how to fix it, with the fix's code: `post's body column is "content" in JSON: tag it json:"body", the name its form and table use`. Boot checks kebab-case IDs and slugs, unique slugs, a renderer and an access ability, a table on each resource, fields that are columns, and two fields on one column.

## The panel's stack and routes

- **`Registrar.Bare`, never inside `Web`.** A panel needs its own `inertia.Middleware` (its root view, shared props and version), and two nested Inertia middlewares answer the panel's version with the host's 409 forever. `Router.Without` excludes a middleware type everywhere, its own value included, so a panel inside `Web` can't swap the host's Inertia middleware for its own (LG3).
- **The session comes from the application's web stack.** `Registrar.Middleware(func(m *laravel.Middleware) { … })` keeps the application's final `*laravel.Middleware`, and the stack takes its `EncryptCookies`, `StartSession` and `ValidateCSRFToken` values from `m.Web` when the router is built. Laravel for Go runs package changes before `Options.Middleware`, on the same value, so the values read are the final ones. This holds until LG1 gives a public accessor; see `roadmap/README.md`'s Laravel for Go table.
- **The stack, in order:** the session parts, `auth.Session[U]`, the panel's `inertia.Middleware` (`RootView: "halogen-<panel>::app"`, `Share`, `Version`, `ErrorPage: "Halogen/Error"`), the root view's data (`inertia.ViewData`) and the toasts' collector; then on each route `auth.Authenticate{}` and the panel's access ability through `auth.Authorize`.
- **Route names** are `halogen.<panel>.<slug>.<verb>` with Laravel's resource verbs (`index`, `create`, `store`, `edit`, `update`) and `actions` for `POST {record}/actions/{action}`, composed with `Router.Prefix(...).Name(...)`. Paths are kebab-case, as Rust's.
- **One views namespace per panel**, `halogen-<panel>`, since a namespace is taken once.

## Resources and capabilities

P67's traits are interfaces of package `halogen`, one to one: `ResourceIdentity`, `ResourceNavigation`, `ResourceSchema`, `ResourceReads`, `ResourceAuthorization`, gathered in `AnyResource`, and the optional ones (`ResourceWrites`, then actions, exports, imports, global search, tenancy and the rest), which the panel finds with a type assertion. A record crosses them as an `any` holding `*M`; the user comes from the context, as `auth.Can` reads it. `*Resource[M, U]` implements them over a model, and a host may implement them over anything else.

A `Policy[M, U]` holds the policy's functions as Laravel for Go writes them, `func() auth.Ability[U]` and `func(*M) auth.Ability[U]`, so a host passes `policies.UpdateProduct` as it is; a missing one allows everyone the panel lets in. Deny with `auth.Deny`, `auth.DenyWithStatus` or `auth.DenyAsNotFound`.

Reads use `model.Query[M]()`: search as an OR group of `OrWhereLike` over the searchable columns, sort only by sortable columns, then by the key, and `Paginate` with `WithQueryString()`; find with `model.FromRouteBy` on the route key.

## Validation and writes

A form validates through Laravel for Go's validator: `validation.FieldRules` is an interface, so each field that the operation writes becomes one, pointing at its field of a scratch `new(M)`, and `r.ValidateInto(scratch, rules...)` binds, validates and answers a failure as the framework answers any form. The resource copies only the written fields to the record and saves their `db.Values`, so nothing outside the form reaches the database. Halogen's own path-keyed runner is for forms with no struct (an action's modal, a filter form, a repeater), until LG2.

## Toasts and shared props

The stack's collector puts a request-scoped list on the context; `halogen.NewNotification(title).Send(ctx)` appends to it, and the collector flashes the list as one `toasts` array with `inertia.Flash` after the handler returns. Texts come from the `en` catalog (`lang.English()`), which the panel shares as `translations` beside `auth` and `panel`. Never flash a single `toast`.

## Renderers and assets

A renderer is a package that the application lists beside the panel (`react.New()`), which registers its embedded bundle with `Registrar.Assets` under `halogen-<renderer>` and serves it with `?id=` hashes, as `packages.md` documents. A panel names it with `Renderer(react.New())` to read its ID and bundle, for the root view's asset URLs and the Inertia version (a hash of `app.js`, `app.css`, `fonts.css` and `manifest.json`). CI writes `go/react/dist`, `go/lang` and `go/schema`'s contract copy; never edit or commit them by hand.

## Parity and tests

- **Builder parity** (`go/halogentest/parity`): every case of `conformance/parity/cases.json` is built in Go or listed for Go in `conformance/parity/known-missing.json` with the phase that builds it; the coverage test fails otherwise. A built case is compared with its frozen corpus file. Expected values come from the contract and its rules, never from Rust's output.
- **Go Shop's smoke runner** (`go/examples/shop/tests/smoke`) runs `conformance/http/smoke/` on Shop's seed, acting as the seeded member who first took the case's persona, with every case it doesn't pass yet in its `known-missing.json` with a phase.
- **Boot errors** are tested by registering a misconfigured panel in `laravel.New` and reading the joined error. A resource defined in a test is only a fixture of misuse.
- Any async feature ships with its fake-based assertion in `halogentest` (D35).

## Go Shop

Go Shop mirrors Rust Shop's domain and seed: the same team, categories and products, in the same order, so the smoke cases' counts and slugs hold for both. Its seed is fixed rows, with no fake data. It holds the Go half of the docs' samples, between `//#region name` and `//#endregion name` markers that the docs include. When Go Shop needs something Halogen's Go edition can't do yet, it leaves it out and records it with its phase; it never fakes it.
