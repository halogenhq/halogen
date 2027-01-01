# Halogen for Laravel Go

What is particular to the Go implementation. The [root guide](../AGENTS.md) holds everything that the languages share and applies here too. Run Go in the module that you change. Besides `tools`, they are this directory, `examples/demo`, `examples/demo/plugins/redirects`, `examples/shop` and the [official plugins](../AGENTS.md#the-official-plugins)' `../plugins/*/go`. A local `go.work` over them is fine and never committed.

## Layout

| Path | Contents |
|---|---|
| `.` | The module `halogenhq.dev/halogen`, whose root package is the panel and the resource |
| `form`, `table`, `entries`, `action`, `widgets`, `export`, `imports`, `navigation` | The builders. `export/xlsx` and `imports/xlsx`, the workbook's writer and reader, keep its library out of an application that leaves them out |
| `accounts`, `tenancy`, `richcontent`, `i18n` | What a host configures and reads |
| `ability` | A policy's abilities with their names |
| `ai`, `api`, `mcp` | What AI clients and scripts reach |
| `assistant` | The panel's assistant |
| `activitylog`, `collaboration`, `dashboardlayouts`, `databasenotifications`, `discussions`, `savedviews` | The stores that keep their rows in the host's database |
| `console` | The commands, with the skills that the module ships in `agents` |
| `views` | The root view |
| `schema` | The wire's Go types on `encoding/json/v2`, its enums and the generated `schema.Icon` constants |
| `react`, `vue`, `svelte` | A package for each renderer, with its bundle in `dist/` and its generator stubs in `stubs/`. A panel selects one with `.Renderer(react.New())` |
| `internal` | What the packages share: the resolution of field pointers (`bind`), each page's props (`pages`), the account flows (`accountflows`), the naming rule (`names`), SQL by dialect (`dialect`), uploads (`files`, `upload`), the embedded catalog (`lang`), the root view's first paint (`layout`), the policy header (`csp`), the bundles (`bundle`, `assets`), the doctor's report (`doctor`), the development server's tools (`devmcp`, behind the `halogen_dev_mcp` build tag, with CI's copy of the docs in `docs`) and more, each with a package comment |
| `halogentest` | The test kit: the assertions of a list, a form, an action and more. `conformance/` runs the suites that test Halogen itself, such as the HTTP cases, and `parity/` holds builder parity's declarations |
| `examples/demo` | The Forge, with its plugin in `plugins/redirects`. It takes what every Forge shares from [`examples/forge`](../examples/forge/README.md): the public files as links, and what it embeds as copies |
| `examples/shop` | Shop, with the docs' samples between `//#region` markers |
| `testdata` | Programs that the compiler must refuse, which the root package's tests build |
| `tools` | The module that pins govulncheck and apidiff |

## Commands

| Area | Command |
|---|---|
| Format and lints | `gofmt -l .`, `golangci-lint run ./...` (the root's `.golangci.yml`), `go tool -modfile=<path to tools/go.mod> govulncheck ./...` and `go mod tidy -diff`, in each module |
| The module's tests | `go test ./...` here, with no database, and `go test -tags halogen_dev_mcp ./console` for `halogen:mcp`. The Forge's cases that read the docs need the tag too, and are skipped without it. `go test ./schema` round-trips the contract |
| The Forge | `DATABASE_URL='sqlite::memory:' go test ./...` in `examples/demo`, then in `plugins/redirects`. A server engine takes its URL. `go test ./tests/conformance` runs the HTTP cases |
| A plugin | `go test ./...` in `../plugins/<name>/go`, on SQLite or on `DATABASE_URL` |
| Shop and its samples | `DATABASE_URL='sqlite::memory:' go test ./...` in `examples/shop` |
| Icons | `go generate ./schema` writes `icons.go` from the contract |

Before a push that changes a package, run `gofmt -l .` and golangci-lint on it, as `golangci-lint run ./form/...`. Install [its binary](https://golangci-lint.run/docs/welcome/install/local/) at the version of the root's `.golangci-lint-version`, which CI reads too. Dependabot doesn't raise that one: change the file and the two `*module.ci.yml.stub` of `console/stubs` together.

A pull request runs the tests on PostgreSQL, and Shop's on SQLite too. The night runs them on the other engines and the assistant's under the race detector, and lints Shop.

## Rules

- **Find the framework's docs** for the resolved version, beside the module source, with `.agents/skills/writing-laravel-go-apps/scripts/docs-path.sh`.
- **Never use `go.laravel.com/internal/...`, `//go:linkname` or reflection into unexported fields.** They reach the framework's internals.
- **Pin Laravel in `go.mod`.** `main` builds on a commit of `0.x` until Laravel 1.0 is tagged.
- **Mount the panel with `app.Bare`.** It carries Halogen's own middleware stack.
- **Leave the database driver to `laravel.Options.Drivers`** in the host. Branch on the connection's dialect.

## Names

| A setter takes | Name |
|---|---|
| A fixed value, or nothing for a flag | `X` |
| Nothing, to turn off a default | `WithoutX` |
| An `Operation` | `XOn` |
| An expression, evaluated in the browser and on the server | `XWhen` |
| A closure, run on the server | `XFunc` |
| A policy's ability | `XFor` |
| A container's size | `XFrom` |

- Name a callback `OnX`, `BeforeX` or `AfterX`. One that performs I/O or reads the request takes `ctx context.Context` first and returns an `error`.
- Give each area a package. A constructor `NewX` returns `*X`. Chain builders through pointer receivers without functional options.
- Pass a pointer to a probe field, as in `form.NewTextInput(&p.Name)`. The panel resolves it to its column at boot.
- Specify the panel's user type once with `halogen.For[U]()`. When a function carries that type and can't infer it from an argument, define it as a method on the value `For` returns, as in `panels.NewResource[models.Product]()` (D77).
- Define enum constants only in `schema` and prefix them with the type name, as in `schema.OperationEdit` and `schema.StatusSuccess` (D71).
- Name routes `halogen.<panel>.<slug>.<verb>`.
- Keep each initialism in one case.

## Code style

- Follow Effective Go. Give every exported name a doc comment that starts with that name.
- Where Rust panics at boot, builders record problems and `Register` returns the joined errors.
- Tell a missing prop from an explicit `null` with `schema.Nullable[T]`.

## Skills

Load `writing-halogen-go-packages` for work in the module: the panel, its stack, accounts, resources, builders, renderer and test kit.

`.agents/skills` copies the skills of `laravel/go`'s `v0.7.0`, `18fecaf2fbb700cb649cdd4cb9f738cc797e3316`: `writing-laravel-go-apps`, `testing-laravel-go-apps`, `upgrading-laravel-go`, `ai-sdk`, `database-and-models`, `validation-and-input`, `auth-and-authorization`, `inertia-frontend` and `queues-and-workflows`.
