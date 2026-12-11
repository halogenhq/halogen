# Halogen for Laravel for Go

This directory is Halogen's Go module, `halogenhq.dev/halogen`: the admin panel for Laravel for Go applications (`go.laravel.com`). It is the Go edition of the same product as the Rust crates in [`rust/`](../rust): one design, one wire contract in [`contract/`](../contract/README.md) and one renderer, so a panel that Go serves looks and behaves as the Rust one does, and the same conformance data in [`conformance/`](../conformance) holds both to it.

The Go edition is a spike. It holds one resource, the products of Shop, the guide's store: a list with a text column, search and sorting, and a create and edit form. It proves the design end to end on Laravel for Go: the contract in Go types, the renderer's bundle served from a Go binary with no Node, and Shop's smoke cases passing on SQLite and PostgreSQL. The rest of the Rust edition's features come to Go after 1.0, in the Go parity phase (P70), and [the spike's record](../roadmap/spike/s6-go-edition.md) says what the spike learned for it to build on.

## A panel

A panel is a Laravel for Go package. Your application lists it in `laravel.Options.Packages`, with its renderer and its resources:

```go
laravel.Options{
	Packages: []laravel.Package{
		halogen.NewPanel("admin", policies.ViewPanel).
			Renderer(react.New()).
			Resources(admin.Products()),
	},
}
```

`halogen.NewPanel` takes the panel's ID and the ability that lets a user in, a function over the request's context and the signed-in user that returns an error to refuse them. The panel serves its pages under `/admin` with its own middleware stack, outside your application's web group, and names its routes `halogen.<panel>.<slug>.<verb>`, such as `halogen.admin.products.index`, with Laravel's resource verbs.

A resource takes its form and its table as functions over a probe, a zero value of its model, so each builder names a column by a pointer to its field:

```go
func Products() *halogen.Resource[models.User, models.Product] {
	return halogen.NewResource[models.User, models.Product]().
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Sortable().Searchable())
		})
}
```

The compiler checks that the field exists, and the panel resolves each pointer to its column when it registers, through the model's database tags. A builder records the problems it finds, such as a pointer that isn't a field of the probe, and the panel's `Register` returns them all, joined with `errors.Join`, so the application refuses to start and names each one. Laravel may call `Register` more than once on the same value, so it sets the panel up the same way each time.

The resource's slug and labels come from the model's name by the contract's naming rule, the same in Go and Rust: `Product` is `products`, "Product" and "Products". The renderer, `react.New()` from `halogenhq.dev/halogen/react`, embeds the panel's prebuilt bundle and serves it under its own asset namespace, with hashed URLs that browsers cache.

## Names

Each Halogen concept has one name in every language, and Go spells the grammar around it as Effective Go and Laravel for Go do:

- **Packages** mirror the Rust modules, each a short lowercase word: `halogen` (the panel, the resource, plugins and the shared enums), `form`, `table`, and as Go parity ports them `entries`, `action`, `widgets`, `export` and `imports`, beside `schema`, `react` and `halogentest`.
- **Constructors** are `NewX` in their area's package and return `*X`, whose type keeps the concept's name: `form.NewTextInput(&p.Name)` returns a `*form.TextInput`, and `halogen.NewPanel` a `*halogen.Panel`. Builders chain through pointer receivers that return the same pointer.
- **Setters** are named by what they take, in one family per setting: `X(value)` or `X()` for a flag, `WithoutX()` to turn off a default, `XOn(halogen.OperationEdit)`, `XWhen(expression)` for an expression evaluated in the browser and on the server, `XFunc(func)` for a function the server runs, `XFor(ability)` for a policy ability and `XFrom(halogen.ContainerSizeMd)`. No setter takes a `bool`.
- **Callbacks** that do I/O or read the request take `ctx context.Context` first and return an `error`; a formatter over the record takes neither.
- **Constants** carry their type's name (`halogen.OperationCreate`, `halogen.OperationEdit`, `halogen.OperationView`), and an initialism keeps one case (`URL`, `ID`, `OAuth`).

## Layout

| Path | Contents |
|---|---|
| `go.mod` | The module `halogenhq.dev/halogen`, on Go 1.27 and `go.laravel.com` at the lowest version it supports |
| `*.go` | The package `halogen`: the panel, its middleware stack and routes, the resource, the renderer interface and the naming rule |
| `form/`, `table/` | The form's fields and the table's columns |
| `internal/` | What the packages share and keep to themselves, such as resolving a probe's field pointers to columns |
| `schema/` | The contract's types on `encoding/json/v2`, with `schema.Nullable[T]` for a field that may be absent or `null`, and the contract suite |
| `schema/contract/` | The contract, a copy of the repository's `contract/` that the package embeds |
| `react/` | The React renderer, whose `dist/` is a copy of the bundle that `packages/react` builds, embedded with `//go:embed all:dist` |
| `lang/` | The `en` catalog, a copy of `packages/core/lang/en.json`, embedded |
| `halogentest/` | The test kit: the HTTP case runner over `conformance/http`, the builder parity runner (`parity/`) and the contract's validation of every response a test reads |
| `examples/shop/` | Go Shop, a module of its own with `replace halogenhq.dev/halogen => ../..`, so it stays out of this module's zip |
| `tools/` | The tools module, with golangci-lint and govulncheck |

A Go module can't embed files outside its directory, so the bundle, the catalog and the contract are copies. CI writes them: the `build` workflow commits them after a merge to `main` that changes their sources, and the `tests` workflow writes them afresh before any job reads them and fails when a copy differs from its source. The bundle's copy is real files, since Go's module zips drop symbolic links. A pull request never contains them.

## Development

Go runs in this directory, with Go 1.27 or later:

```shell
cd go
gofmt -l .
go vet ./...
go tool -modfile=tools/go.mod golangci-lint run ./...
go tool -modfile=tools/go.mod govulncheck ./...
go test ./...
```

Go Shop is a module of its own, checked the same way from `go/examples/shop` with `-modfile=../../tools/go.mod`. Its tests need a database: set `DATABASE_URL` to a SQLite or PostgreSQL URL. A local `go.work` that uses both modules is fine, and is never committed.

To test with a bundle, a catalog or a contract that you changed, build the frontend at the repository's root (`npm ci`, then `npm run build`), copy `packages/react/dist/panel` into `go/react/dist`, `packages/core/lang/en.json` into `go/lang/en.json` and `contract/v1` into `go/schema/contract/v1`, and put the copies back before you commit:

```shell
git restore --source=HEAD --staged --worktree -- go/react/dist go/lang/en.json go/schema/contract
git clean -fdq -- go/react/dist go/schema/contract
```

CI's `go` job runs `go vet`, golangci-lint, govulncheck and `go test ./...` in this module and in Go Shop, against `go.laravel.com`'s minimum version, its latest tag and its `0.x` branch.

## Tests

The Go edition runs the conformance suites that the Rust edition runs, from the same neutral data:

- **The contract suite** (`go test ./schema`) validates every corpus file and every presence case against the embedded contract with santhosh-tekuri/jsonschema v6, and round-trips each to equal JSON, so a field that may be absent or `null` keeps its three states.
- **Builder parity** (`go test ./halogentest/parity`) builds each declaration of `conformance/parity/cases.json` that Go implements and compares what it emits with the frozen corpus file. A case Go doesn't build yet has an entry for Go in `conformance/parity/known-missing.json`, with the phase that will build it.
- **The naming rule** passes `conformance/vectors/names.json`, so a model's name gives the same slug and labels in both languages.
- **The HTTP cases** run through `halogentest`, which acts as the seeded staff member of each case's role and validates every page and JSON response against the contract. Go Shop runs Shop's smoke cases, `conformance/http/smoke`, on SQLite and PostgreSQL.

## Versions

The module is untagged while it is a spike: depend on a commit, which Go records as a pseudo-version. At the release that completes Go parity, the Go module joins the product's version, with a tag such as `go/v1.3.0` beside `v1.3.0` on the same commit, and every release from then on tags both. A Go tag is cut only on green CI and never moved; a bad version is retracted with a `retract` directive.

## Laravel for Go

Halogen uses only Laravel for Go's public API. Where the framework lacks something a panel needs, Halogen meets the need with its own code and asks upstream for a bug fix or a small public API, worded as any application's problem: the asks are LG1 to LG13 in [the roadmap's Upstream section](../roadmap/README.md#upstream-laravel-for-go). The panel's own middleware stack is one of them: a panel's pages inside the application's web group would run under two Inertia middlewares, which disagree on the asset version, so the panel registers its routes with `app.Bare` and builds its stack from the web group's session and CSRF middleware.

## License

Halogen is open-source software licensed under the [MIT license](../LICENSE.md).
