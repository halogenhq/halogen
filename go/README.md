# Halogen for Laravel for Go

This directory is Halogen's Go module, `halogenhq.dev/halogen`: the admin panel for Laravel for Go applications (`go.laravel.com`). It is the Go edition of the same product as the Rust crates in [`rust/`](../rust): one design, one wire contract in [`contract/`](../contract/README.md) and one renderer, so a panel that Go serves looks and behaves as the Rust one does, and the same conformance data in [`conformance/`](../conformance) holds both to it.

The Go edition began as a spike, whose [record](../roadmap/spike/s6-go-edition.md) says what it proved, and the Go parity phase (P70) brings it to the Rust edition's level, wave by wave, beside the 1.0 gate. Two applications hold it to that: Go Shop, the guide's store, whose files are the Go edition's samples, and The Forge in Go, the reference app on the Rust edition's domain and seed, which answers the HTTP cases of `conformance/http`.

## A panel

A panel is a Laravel for Go package, and so is its renderer. Your application lists both in `laravel.Options.Packages`:

```go
laravel.Options{
	Packages: []laravel.Package{
		react.New(),
		halogen.NewPanel("admin", policies.ViewPanel()).
			Renderer(react.New()).
			Resources(admin.Products()),
	},
}
```

The renderer, `react.New()` from `halogenhq.dev/halogen/react`, embeds the panel's prebuilt bundle and serves it under its own asset namespace, `halogen-react`, with hashed URLs that browsers cache. An asset namespace is registered once per application, so the renderer is a package of its own, which every panel that draws with it names through `Renderer`.

`halogen.NewPanel` takes the panel's ID and the `auth.Ability` that lets a user in, a function over the request's context and the signed-in user that returns an error to refuse them. The panel serves its pages under `/<id>`, `/admin` here, or the path that `Path` sets, with its own middleware stack outside your application's web group, registers its root view under its own views namespace, `halogen-<id>`, and names its routes `halogen.<panel>.<slug>.<verb>`, such as `halogen.admin.products.index`, with Laravel's resource verbs.

## A resource

A resource names its model and its user type, since Go infers neither from its setters. It takes its policy's abilities, as your application's policies write them, and its form and its table as functions over a probe, a zero value of its model, so each builder names a column by a pointer to its field:

```go
func Products() *halogen.Resource[models.Product, models.User] {
	return halogen.NewResource[models.Product, models.User]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable().Sortable())
		})
}
```

The compiler checks that the field exists, and the panel resolves each pointer to its column when it registers, through the model's database tags. A form validates through Laravel for Go's own validator, with each field's rules and those that the resource's `RulesFunc` adds for the user and the record.

The policy must hold `ViewAny`, `Create`, `Update` and `Delete`, where Rust's compiler refuses a policy without one of them: an operation is never open because its ability was left out. An operation that every user of the panel may do takes an ability that returns nil. `View` may be left out, and then a user views the records they may update.

A builder records the problems it finds, such as a pointer that isn't a field of the probe, a resource with no table or a policy without an ability, and the panel's `Register` returns them all, joined with `errors.Join`, so the application refuses to start and names each one. Laravel may call `Register` more than once on the same value, so it sets the panel up the same way each time.

The resource's slug and labels come from the model's name by the contract's naming rule, the same in Go and Rust: `Product` is `products`, "Product" and "Products". `Slug`, `ModelLabel`, `PluralModelLabel` and `NavigationLabel` set them by hand.

A resource's writes run between its hooks. `MutateBeforeFill` changes the values that the edit page starts from, and `MutateBeforeCreate` and `MutateBeforeSave` the values that a write takes, through a `halogen.FormData[M]` that reads and sets them by the same field pointers; `BeforeCreate`, `AfterCreate`, `BeforeSave`, `AfterSave`, `BeforeDelete` and `AfterDelete` run around the write, and an error from any of them halts it. A panel with `DatabaseTransactions` runs each write in a transaction, which a resource leaves with `WithoutDatabaseTransactions`, such as one whose `AfterCreate` sends mail. `FormLockedFunc` locks a record's form with a reason, which a save checks again on the record that it reads with its row locked, inside its transaction.

## Names

Each Halogen concept has one name in every language, and Go spells the grammar around it as Effective Go and Laravel for Go do:

- **Packages** mirror the Rust modules, each a short lowercase word: `halogen` (the panel, the resource, the capability interfaces, the naming rule and the shared enums), `form`, `table` and `action`, and as Go parity ports them `entries`, `widgets`, `export` and `imports`, beside `schema`, `react`, `lang` and `halogentest`.
- **Constructors** are `NewX` in their area's package and return `*X`, whose type keeps the concept's name: `form.NewTextInput(&p.Name)` returns a `*form.TextInput`, and `halogen.NewPanel` a `*halogen.Panel`. Builders chain through pointer receivers that return the same pointer.
- **Setters** are named by what they take, in one family per setting: `X(value)` or `X()` for a flag, `WithoutX()` to turn off a default, `XOn(halogen.OperationEdit)`, `XWhen(expression)` for an expression evaluated in the browser and on the server, `XFunc(func)` for a function the server runs, `XFor(ability)` for a policy ability and `XFrom(size)` for a container size. No setter takes a `bool`. A builder's setter owns the concept's name, so an interface that reads the value does so through another method, such as `Labels()`.
- **Callbacks** for a moment are `OnX`, `BeforeX` or `AfterX`. A callback that does I/O or reads the request takes `ctx context.Context` first and returns an `error`; a formatter over the record takes neither.
- **Constants** carry their type's name (`halogen.OperationCreate`, `halogen.OperationEdit`, `halogen.OperationView`, `halogen.StatusSuccess`), and an initialism keeps one case (`URL`, `ID`, `OAuth`).

## Layout

| Path | Contents |
|---|---|
| `go.mod` | The module `halogenhq.dev/halogen`, on Go 1.27 and `go.laravel.com` at the lowest version it supports |
| `*.go` | The package `halogen`: the panel, its middleware stack, routes, tenants and pages, the resource with its writes, hooks, action runs, relation managers and capability interfaces, the renderer interface, toasts, events and the naming rule |
| `views/` | The panel's root view, embedded |
| `form/`, `table/` | The form's fields and layouts, and the table's columns, filters and tabs |
| `action/` | The actions as Go types: record, bulk, form, URL and client actions, groups, the built-in actions and the actions of a relation manager |
| `internal/` | What the packages share and keep to themselves: resolving a probe's field pointers to columns, the bound form and table, field access and states, the validation of a form's input, the grid and Markdown |
| `i18n/` | The catalogs per locale, from the panel and the host |
| `console/` | The `make:halogen-*` and `halogen:*` commands |
| `schema/` | The contract's types on `encoding/json/v2`, with `schema.Nullable[T]` for a field that may be absent or `null`, and the contract suite |
| `schema/contract/v1` | The contract, a copy of the repository's `contract/v1` that the package embeds |
| `react/` | The React renderer, whose `dist/` is a copy of the bundle that `packages/react` builds, embedded with `//go:embed all:dist` |
| `lang/` | The `en` catalog, a copy of `packages/core/lang/en.json`, embedded |
| `halogentest/` | The test kit: the HTTP case runner over `conformance/http`, the builder parity runner with Go's declarations in `parity/`, the smoke test of a resource, the action calls, the table, form page and relation manager assertions, the write, security and action events' assertions, and the contract's validation of every response a test reads |
| `examples/shop/` | Go Shop, a module of its own with `replace halogenhq.dev/halogen => ../..`, so it stays out of this module's zip |
| `examples/demo/` | The Forge in Go, a module of its own in the same way, which [its README](examples/demo/README.md) describes |
| `tools/` | The tools module, with golangci-lint and govulncheck |

A Go module can't embed files outside its directory, so the bundle, the catalog and the contract are copies. The contract's copy is committed with each change to `contract/v1`, as Rust's is. The bundle and the catalog are built, so CI writes their copies: the `build` workflow commits them after a merge to `main` that changes their sources, and the `tests` workflow writes them afresh before any job reads them. Both workflows fail when a copy differs from its source. The bundle's copy is real files, since Go's module zips drop symbolic links. A pull request never contains the bundle's or the catalog's copy.

## Development

Go runs in this directory, with Go 1.27 or later. The packages embed the bundle and the catalog, so build the frontend at the repository's root first (`npm ci`, then `npm run build`), and copy `packages/react/dist/panel` into `go/react/dist` and `packages/core/lang/en.json` into `go/lang/en.json`. Then:

```shell
cd go
gofmt -l .
go vet ./...
go tool -modfile=tools/go.mod golangci-lint run ./...
go tool -modfile=tools/go.mod govulncheck ./...
go test ./...
```

Go Shop and The Forge are modules of their own, checked from `go/examples/shop` and `go/examples/demo` with `go vet ./...` and `go test ./...`. Their tests run on SQLite in memory, or on PostgreSQL when `DATABASE_URL` names a database. A local `go.work` that uses the modules is fine, and is never committed.

A change to `contract/v1` copies it into `go/schema/contract/v1` in the same commit. Put the bundle's and the catalog's copies back before you commit:

```shell
git restore --source=HEAD --staged --worktree -- go/react/dist go/lang/en.json
git clean -fdq -- go/react/dist go/lang/en.json
```

CI's `go` job runs `go vet`, golangci-lint, govulncheck and `go test ./...` in this module, and `go vet` and `go test ./...` in Go Shop on SQLite and PostgreSQL, against `go.laravel.com`'s minimum version, its latest tag and its `0.x` branch.

## Tests

The Go edition runs the conformance suites that the Rust edition runs, from the same neutral data:

- **The contract suite** (`go test ./schema`) validates every corpus file and every presence case against the embedded contract with santhosh-tekuri/jsonschema v6, and round-trips each to equal JSON, so a field that may be absent or `null` keeps its three states.
- **Builder parity** (`go test ./halogentest/parity`) builds each declaration of `conformance/parity/cases.json` that Go implements, through `halogentest.ReadParity`, and compares what it emits with the frozen corpus file. A case Go doesn't build yet has an entry for Go in `conformance/parity/known-missing.json`, with the phase that will build it.
- **The naming rule** passes `conformance/vectors/names.json`, so a model's name gives the same slug and labels in both languages.
- **The HTTP cases** run through `halogentest.ReadHTTPCases`, which acts as the seeded staff member of each case's role and validates every page and JSON response against the contract. The Forge in Go runs every case outside `smoke/` and lists each one that it doesn't pass yet, with its phase, in `examples/demo/tests/conformance/known-missing.json`. Go Shop runs Shop's smoke cases, `conformance/http/smoke`, on SQLite and PostgreSQL, and passes every one.
- **The smoke test** of a resource, `halogentest.AssertResourceSmoke`, walks its list with each sort, filter and tab, its pages and its writes as a user whom its policy allows everything, and refuses each denied user what the policy denies them, checking every page against the contract.

## Versions

The module is untagged until Go parity completes: depend on a commit, which Go records as a pseudo-version. At the release that completes Go parity, the Go module joins the product's version, with a tag such as `go/v1.3.0` beside `v1.3.0` on the same commit, and every release from then on tags both. A Go tag is cut only on green CI and never moved; a bad version is retracted with a `retract` directive.

## Laravel for Go

Halogen uses only Laravel for Go's public API. Where the framework lacks something a panel needs, Halogen meets the need with its own code and asks upstream for a bug fix or a small public API, worded as any application's problem: the asks are in [the roadmap's Upstream section](../roadmap/README.md#upstream-laravel-for-go). The panel's own middleware stack is one of them: a panel's pages inside the application's web group would run under two Inertia middlewares, which disagree on the asset version, so the panel registers its routes with `app.Bare` and builds its stack from the web group's cookie encryption, session and CSRF middleware, as the application configured them.

## License

Halogen is open-source software licensed under the [MIT license](../LICENSE.md).
