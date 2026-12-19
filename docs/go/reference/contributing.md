---
title: Develop and check this edition
description: Find the Go code, run the module's and the example apps' checks and review generated sources for a contribution.
type: how-to
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Read `AGENTS.md`, the `writing-halogen-go-packages` skill and the [shared contribution guide](../../shared/contributing.md). A Go change includes its tests, a use in The Forge where the magazine needs it and documentation with samples in Shop.

## Find the code you need

Run Go in each module’s directory and npm at the repository root. Start a change to the wire in `contract/v1`. Shared browser logic belongs in core and framework-specific code in the renderer.

| Path | Responsibility |
|---|---|
| `contract/v1` | The JSON Schema files of the schema, the page props, the records, the flash, the errors, the query string, uploads and broadcasts |
| `conformance/corpus` | The frozen schema corpus, which each language's builders reproduce and every renderer draws |
| `conformance/parity` | Builder parity's lists: the corpus files a language doesn't build yet, in `known-missing.json`, and the differences a language keeps on purpose, in `accepted.json` |
| `conformance/contract`, `conformance/vectors` | The contract's presence cases, and the expression and field-state cases that each evaluator agrees on |
| `conformance/http` | HTTP cases that each language's Forge answers the same, and Shop's smoke cases in `smoke/` |
| `conformance/previews` | The frozen scene of each previewed docs sample, by region, which both editions compare their samples with |
| `conformance/browser` | The browser suite: Playwright scenarios, accessibility and screenshot checks against a running Forge |
| `go` | The module `halogenhq.dev/halogen`. Its root package, `halogen`, holds the generic glue: the panel with its stack, routes, login and tenants, the resource and the store resource, which the panel reads through the sealed `PanelResource`, where actions are placed and how they run, toasts, events, the interfaces of the optional stores, and the panel's root view in `views/` |
| `go/form`, `go/table`, `go/entries` | The builders of a resource's form, table and infolist |
| `go/action`, `go/widgets` | The actions as types, with the built-in View, Edit and Delete, groups and URL and client actions, and the widgets of dashboards and resource pages. Like the builders, they never import the root package |
| `go/internal` | Shared services for field binding, naming, security headers, colours, bundles, asset modules, the embedded English fallback (`lang`), layout, uploads, discussions, drafts and test hooks |
| `go/schema` | The contract's types and enums, such as `schema.OperationEdit`, with a constant for each built-in icon, tested against the copy of the contract that the package embeds |
| `go/react` | The React renderer's package, `react.New()`, and its copy of the bundle in `dist/`, which CI builds and commits |
| `go/console` | `halogen:install`, `halogen:doctor`, `halogen:stubs`, `halogen:prune` and the `make:halogen-*` generators, with their stubs |
| `go/halogentest` | The test kit: the contract's checks, the boot checks of a panel and a resource, the action calls and their assertions, and the write and security events' assertions. `conformance/` runs what tests Halogen itself, the HTTP cases, the development server's and builder parity, whose declarations are in `parity/` |
| `go/examples/demo` | The Forge in Go: its domain and seed, the HTTP cases' runner with its `known-missing.json`, and the Redirects plugin, a module of its own in `plugins/redirects` |
| `go/examples/shop` | Go Shop: the documentation's samples as regions of its files, its factories, the smoke cases' runner and the scene test, which compares each previewed sample with `conformance/previews` |
| `go/tools` | The tools module: golangci-lint and govulncheck at pinned versions |
| `packages/core` | Shared types, logic, registry, styles, custom elements and interface keys for English and Vietnamese |
| `packages/react` | Renderer components, pages, layouts and hooks, built into its `dist/panel` |
| `packages/conformance` | Renderer suites over the schema corpus and the custom-element fixtures |
| `docs` | User documentation |
| `roadmap` | Phase specifications and design decisions |

## Run the Go checks [#run-the-rust-checks]

Use the toolchain that `go.mod`'s `go 1.27` selects, whose `gofmt` reads generic methods. The module embeds the renderer's bundle and the catalog, so nothing compiles until `go/react/dist` and `go/internal/lang/en.json` hold their copies. The build workflow commits them after each merge to `main`, and [Leave the build output to CI](#leave-the-build-output-to-ci) makes them from your checkout.

Run the module's checks in `go/`, then each example app's and the Redirects plugin's. The apps' tests use SQLite in memory unless `DATABASE_URL` names a PostgreSQL database.

```shell
cd go
gofmt -l .
go tool -modfile=tools/go.mod golangci-lint run ./...
go tool -modfile=tools/go.mod govulncheck ./...
go test ./...
cd examples/shop
go tool -modfile=../../tools/go.mod golangci-lint run ./...
go test ./...
cd ../demo
go tool -modfile=../../tools/go.mod golangci-lint run ./...
go test ./...
cd plugins/redirects
go tool -modfile=../../../../tools/go.mod golangci-lint run ./...
go test ./...
```

One configuration, `go/.golangci.yml`, covers every module. It runs golangci-lint's standard linters, govet among them, errorlint and revive's `exported` rule, which asks for a doc comment on each exported name, and checks the format that gofmt and goimports write. The docs' samples in Shop need no such comments, since a page prints them as a reader writes them.

In `go/`, `go test ./...` runs the contract's suite in `schema`, which validates and round-trips the corpus and the presence cases, and builder parity in `halogentest/parity`, which builds each corpus file's cases and compares the form, infolist, resource, dashboard and widget data that the builders make with the frozen file. It also compiles each package's `Example` functions and compares the output of those that state one. The Forge runs the HTTP cases with `HTTPCases.RunEach`, each case as a subtest on a seeded client that the case's `env` configures. Its `known-missing.json` lists the cases it doesn't pass yet, each with the phase that passes it, and the runner runs those as well and fails on a listed case that passes, which keeps the list true. Shop runs the smoke cases on the same runner and passes every one.

A local `go.work` that uses the module and an app is fine, as long as it stays uncommitted. Each pull request runs the module, both apps and the plugin on SQLite against Laravel for Go's minimum, which `go.mod` requires, and The Forge, the plugin and Shop's smoke cases on PostgreSQL too. A nightly run adds MySQL, MariaDB, an older PostgreSQL release and Laravel for Go's latest tag, and a weekly one its `0.x` branch.

## Run the frontend checks

Install the pinned Node toolchain from the root lock file, and build before the static checks that read the bundle. The checks cover neutrality, unused code, generated component props, formatting, catalogs and selector rules, and Vitest runs core's logic and the renderer's conformance.

```shell
npm ci
npm run copies
npm run check
npm run types:check
npm test
```

## Leave the build output to CI

Core and every official plugin maintain complete [English and Vietnamese catalogs](../panels/languages.md). Change both translations together. Core's `packages/core/lang/en.json` defines the message keys. The Forge loads the Vietnamese interface messages from `resources/lang/halogen/vi.json` alongside its own column names. Edit the source under `rust/examples/demo` and let CI copy it to Go.

The coverage test in `go/examples/demo/tests/panel/languages_test.go` checks Vietnamese against the English keys. Vietnamese uses `.other` for every count. The panel's boot check covers every locale in each registered plugin catalog, including those the panel doesn't offer.

A backend package can embed files only within its directory. Use `npm run copies` to build local copies when you need them.

| Source | CI copies |
|---|---|
| `packages/react/dist/panel` | `rust/halogen-react/dist` and `go/react/dist` |
| `packages/react/stubs` | `rust/halogen-react/stubs` and `go/react/stubs` |
| `packages/core/lang/en.json` | The fallback in `rust/halogen/resources/lang/en.json` and `go/internal/lang/en.json` |
| `rust/examples/demo/resources/lang` | The Go Forge's interface and application catalogs under `go/examples/demo/resources/lang` |
| `docs` | The `docs.json` files for `halogen:mcp` in `rust/halogen/resources/dev-mcp` and `go/internal/devmcp/resources` |
| The Forge's theme and components | Its stylesheet and asset module in `rust/examples/demo/public/build` |

Edit the source of each copy. Check for unrelated edits before restoring the committed build output.

```shell
npm run copies:restore
```

Include both backend copies of `contract/v1` and `conformance/dev-mcp/server.json` when changing their sources. The contract copies live in `rust/halogen-schema/contract/v1` and `go/schema/contract/v1`. CI runs `npm run copies:check` to compare each copy with its source.

## Review generated files

Generated types go in the same commit as their sources. The frozen corpus, the HTTP cases and the preview scenes are expected data, which no test writes, so a new behaviour adds cases of its own, with their checksums and builder-parity declarations, and leaves released values as they are. A corpus file's Go declaration goes in `go/halogentest/parity`, keyed by the file's path under `conformance/corpus`, and Go's entry for that file, which names it without its version directory and `.json`, leaves `conformance/parity/known-missing.json` in the same change. A difference that Go keeps on purpose is an entry of `conformance/parity/accepted.json`, named the same way, with the replaced values and a note.

| Command or test | Output to review |
|---|---|
| `npm run contract:types --workspace @halogenhq/core`, which `npm run check` runs | `packages/core/src/contract.gen.ts`, generated from `contract/v1` |
| `go generate ./schema` in `go/` | `go/schema/icons.go`, the `schema.Icon` constants of the contract's icon names |
| `go test ./halogentest/parity` in `go/` | Each built case against its frozen corpus file, and every corpus file built or listed as known missing |
| `go test ./tests/scenes` in Go Shop | Each previewed Go sample against its frozen scene in `conformance/previews` |

## Exercise the feature in The Forge

A behaviour goes where the magazine's domain needs it, in the Go Forge as in the Rust one. Behaviour that both backends share becomes an HTTP case acting as a seeded `Role`, with the environment it needs in its `env` and the records it needs in The Forge's seed, which the Go Forge's runner answers once the case leaves its `known-missing.json`. Behaviour that only Go shows becomes a feature test of the Go Forge, and pure logic gets unit tests beside it. An async behaviour comes with a test-kit assertion over its framework fake, such as `halogentest.AssertWriteEvent` over Laravel for Go's `eventtest` fake.

Serve only processes of your own checkout, on free ports from 8001 up, and never the maintainer's database or server. Expected conformance values come from the contract.

## Write the docs

Start from the writing skill, the outline and Shop's inventory. A change rewrites each page it affects whole, and a Go page keeps its Rust page's H2 and H3 headings. A Go sample is code of Go Shop between `//#region <id>` and `//#endregion <id>` markers, under the ID of the Rust sample it translates, and the page includes it with `::include[<path>#<id>]`. Headings stay language-neutral, and facts of the protocol and the frontend go in `docs/shared`.

| Sample | Go form |
|---|---|
| Application code | A region of the Go Shop file that holds it |
| Test | A region of a `_test.go` file of Go Shop, which `go test` runs |
| Code the compiler rejects | The compiler's output in a `text` fence, with the code named in the prose |
| A package's use on pkg.go.dev | An `Example` function in the package's `example_test.go`, over a small model of its own |
| An API that Go doesn't have | No Go page: the page stays in `docs/go/known-missing.json` with the phase that writes it |

The docs test reads every Go page and every region of Go Shop beside the Rust edition's. It is a test of Rust Shop, so it runs in `rust/`:

```shell
(cd go/examples/shop && go vet ./... && go test ./...)
(cd rust && cargo test -p halogen-shop --test docs_pages)
```

A sample's ID is the name of its Rust region, which keeps its name when the Rust page moves or adds samples, so Go Shop's regions keep theirs too. A previewed sample's frozen scene in `conformance/previews` goes by the same ID, and Go Shop's scene test registers each previewed region it holds.

## Follow the conventions

One concept has one name in every language and on the wire. A constructor is `NewX` in its area's package and returns `*X`, and a builder chains through pointer receivers and takes a pointer to a field of the probe. Setters tell apart a fixed value, an operation, an expression, a callback, an ability and a size as `X`, `XOn`, `XWhen`, `XFunc`, `XFor` and `XFrom`, with `WithoutX` for an opt-out, and none takes a `bool`. A builder records its problems for `Register`, which joins them, and never panics.

Format with `gofmt`, start the doc comment of every exported name with that name, and keep golangci-lint clean. An unexported name takes a comment only for a reason that its code doesn't show. Name a built-in icon by its constant, such as `schema.IconStar`. Schema props are camelCase, record attributes keep their column names and query strings are snake_case. A change deletes the code and dependencies it supersedes.

## Open the pull request

A contribution is a focused branch with a change that reads well in review. CI runs the checks of the areas it touches, and its `ci` check reports them all; the pull request merges once it passes. The `e2e` label runs the browser suite against both Forges, and the `update snapshots` label retakes the screenshot baselines for an intended visual change.

## Release workflow

Every package carries one product version, and the release workflow publishes the artifacts in dependency order once the release branch passes CI with the full matrix. From the release that completes Go parity, each release `vX.Y.Z` also tags the Go module `go/vX.Y.Z`, as Go names the tags of a module in a subdirectory. The project's workflow and release policy are in the [shared contribution guide](../../shared/contributing.md) and the [support policy](../../shared/support-policy.md).

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
- How-to: [Contribute to Halogen](../../shared/contributing.md)
