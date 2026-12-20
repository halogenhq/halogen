---
title: Develop and check a contribution
description: Find the Go code, run the module's and the example apps' checks and review generated sources for a contribution.
type: how-to
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Start with `AGENTS.md`, `writing-halogen-go-packages` and the [shared contribution guide](../../shared/contributing.md). Include tests and a use case from The Forge. Put runnable documentation samples in Shop.

## Find the code you need

Run Go commands inside the relevant module and npm at the repository root. Start wire changes in `contract/v1`. Put shared browser code in core and framework-specific code in the renderer.

| Path | Responsibility |
|---|---|
| `contract/v1` | The JSON Schema files of the schema, the page props, the records, the flash, the errors, the query string, uploads and broadcasts |
| `conformance/corpus` | The frozen schema corpus, which each language's builders reproduce and every renderer draws |
| `conformance/parity` | Builder parity's lists: the corpus files a language doesn't build yet, in `known-missing.json`, and the differences a language keeps on purpose, in `accepted.json` |
| `conformance/contract`, `conformance/vectors` | The contract's presence cases, and the expression and field-state cases that each evaluator agrees on |
| `conformance/http` | HTTP cases that each language's Forge answers the same, and Shop's smoke cases in `smoke/` |
| `conformance/previews` | The frozen scene of each previewed docs sample, by region, which both implementations compare their samples with |
| `conformance/browser` | The browser suite: Playwright scenarios, accessibility and screenshot checks against a running Forge |
| `go` | The module `halogenhq.dev/halogen`. Its root package, `halogen`, holds the generic glue: the panel with its stack, routes, login and tenants, the resource and the store resource, which the panel reads through the sealed `PanelResource`, where actions are placed and how they run, toasts, events, the interfaces of the optional stores, and the panel's root view in `views/` |
| `go/form`, `go/table`, `go/entries` | The builders of a resource's form, table and infolist |
| `go/action`, `go/widgets` | The actions as types, with the built-in View, Edit and Delete, groups and URL and client actions, and the widgets of dashboards and resource pages. Like the builders, they never import the root package |
| `go/internal` | Shared services for field binding, naming, security headers, colours, bundles, asset modules, the embedded English and Vietnamese catalogs (`lang`), layout, uploads, discussions, drafts and test hooks |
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

Use the toolchain from `go.mod`. The module embeds `go/react/dist` and both catalogs in `go/internal/lang`. If you edit their sources, [build the copies](#leave-the-build-output-to-ci) before compiling.

Check the module, both example applications and the Redirects plugin. The examples use in-memory SQLite unless you point `DATABASE_URL` at PostgreSQL.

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

`go/.golangci.yml` applies to every module. It checks `gofmt` and `goimports` formatting and runs the standard linters including `govet`, plus `errorlint` and `revive`'s `exported` rule. Document each exported name except in Shop samples printed as readers write them.

In `go/`, `go test ./...` validates and round-trips the corpus and presence cases in `schema`. `halogentest/parity` compares generated forms, infolists, resources, dashboards and widgets with each frozen file. Tests compile package `Example` functions and compare any declared output.

The Forge uses `HTTPCases.RunEach` to run each case as a subtest with a seeded client and its `env`. Its `known-missing.json` names failing cases and the phases that own them. They still run and a listed case that passes fails the check. Shop runs all smoke cases with the same runner.

Keep local `go.work` files out of git. Pull requests check the module, examples and plugin on SQLite with the minimum Laravel version. The Forge, Redirects and Shop smoke cases also run on PostgreSQL. Nightly CI adds MySQL, MariaDB, an older PostgreSQL and the latest compatible Laravel patch. Weekly CI tries Laravel's `0.x` branch.

## Run the frontend checks

Use the pinned Node toolchain and the root lock file. Build the bundle before the static checks. They cover neutrality, unused code, generated props, formatting, catalogs and selector rules. Vitest checks core logic and renderer conformance.

```shell
npm ci
npm run copies
npm run check
npm run types:check
npm test
```

## Leave the build output to CI

Edit both [interface catalogs](../panels/languages.md) together. English defines keys and fallback text. Vietnamese uses `.other` for all counts. `go/examples/demo/tests/panel/languages_test.go` checks coverage across both files. Official plugins supply both languages too. Boot checks every registered language, including those outside the picker.

Keep the magazine's wording and column names in `rust/examples/demo/resources/lang/overrides`. CI copies them and the newsroom, portal and records catalogs to the Go Forge.

Use `npm run copies` to populate embedded files and `npm run copies:check` to compare them with their sources.

| Source | CI copies |
|---|---|
| `packages/react/dist/panel` | `rust/halogen-react/dist` and `go/react/dist` |
| `packages/react/stubs` | `rust/halogen-react/stubs` and `go/react/stubs` |
| `packages/core/lang/en.json` and `packages/core/lang/vi.json` | Both files in `rust/halogen/resources/lang` and `go/internal/lang` |
| `rust/examples/demo/resources/lang` | `go/examples/demo/resources/lang` |
| `docs` | The `docs.json` files for `halogen:mcp` in `rust/halogen/resources/dev-mcp` and `go/internal/devmcp/resources` |
| The Forge's theme and components | Stylesheet and asset module in `rust/examples/demo/public/build` |

Check for unrelated edits and restore committed output before submitting.

```shell
npm run copies:restore
```

Commit both backend copies of `contract/v1` and `conformance/dev-mcp/server.json` when you change those sources. The contract copies live in `rust/halogen-schema/contract/v1` and `go/schema/contract/v1`.

## Review generated files

Commit generated types with their sources. Tests never write expected corpus files, HTTP cases or preview scenes. Preserve released values. For changed behavior, add cases with checksums and builder parity declarations.

Key Go declarations in `go/halogentest/parity` by path relative to `conformance/corpus`. Remove the corresponding `conformance/parity/known-missing.json` entry, which omits the version directory and `.json`. Record intentional differences under the same name in `conformance/parity/accepted.json`, with replacement values and a reason.

| Command or test | Output to review |
|---|---|
| `npm run contract:types --workspace @halogenhq/core`, which `npm run check` runs | `packages/core/src/contract.gen.ts`, generated from `contract/v1` |
| `go generate ./schema` in `go/` | `go/schema/icons.go`, the `schema.Icon` constants of the contract's icon names |
| `go test ./halogentest/parity` in `go/` | Each built case against its frozen corpus file, and every corpus file built or listed as known missing |
| `go test ./tests/scenes` in Go Shop | Each previewed Go sample against its frozen scene in `conformance/previews` |

## Exercise the feature in The Forge

Place the feature where the magazine needs it, in both Forges. For shared behavior, write an HTTP case using a seeded `Role`. Put settings in `env` and records in the seed. Remove the case from Go's `known-missing.json` when it passes.

Use Go Forge feature tests for Go behavior and unit tests for pure logic. For asynchronous work, add an assertion over the framework fake, as `halogentest.AssertWriteEvent` does with `eventtest`.

Serve only processes of your own checkout, on free ports from 8001 up, and never the maintainer's database or server. Expected conformance values come from the contract.

## Write the docs

Read the writing skill, outline and Shop inventory. Rewrite each page as a whole. Keep headings language-neutral and match Rust's H2 and H3 anchors outside upgrade guides. Put protocol and frontend facts in `docs/shared`.

Enclose Go Shop code in `//#region <id>` and `//#endregion <id>`. Use the matching Rust region ID and include it with `::include[<path>#<id>]`.

| Sample | Go form |
|---|---|
| Application code | A region of the Go Shop file that holds it |
| Test | A region of a `_test.go` file of Go Shop, which `go test` runs |
| Code the compiler rejects | The compiler's output in a `text` fence, with the code named in the prose |
| A package's use on pkg.go.dev | An `Example` function in the package's `example_test.go`, over a small model of its own |
| An API that Go doesn't have | No Go page: the page stays in `docs/go/known-missing.json` with the phase that writes it |

Check Go Shop's samples and run Rust Shop's docs test to compare the regions and pages in Rust and Go.

```shell
(cd go/examples/shop && go vet ./... && go test ./...)
(cd rust && cargo test -p halogen-shop --test docs_pages)
```

A sample's ID is the name of its Rust region, which keeps its name when the Rust page moves or adds samples, so Go Shop's regions keep theirs too. A previewed sample's frozen scene in `conformance/previews` goes by the same ID, and Go Shop's scene test registers each previewed region it holds.

## Follow the conventions

Keep names consistent across languages and the wire. Define `NewX` in the area's package and return `*X`. Chain pointer receivers and bind fields by pointer into the probe. Use `X`, `XOn`, `XWhen`, `XFunc`, `XFor` and `XFrom` for values, operations, expressions, callbacks, abilities and sizes. Use `WithoutX` to opt out. Avoid boolean setters. Record problems for `Register` to join without panicking.

Format with `gofmt`, start the doc comment of every exported name with that name, and keep golangci-lint clean. An unexported name takes a comment only for a reason that its code doesn't show. Name a built-in icon by its constant, such as `schema.IconStar`. Schema props are camelCase, record attributes keep their column names and query strings are snake_case. A change deletes the code and dependencies it supersedes.

## Open the pull request

Keep the branch focused. The required `ci` check collects results for affected areas and the pull request merges when it passes. Use `e2e` for browser coverage against both Forges and `update snapshots` to retake baselines for an intentional change.

## Release workflow

Halogen 0.5.0 is the first release of `halogenhq.dev/halogen`. It uses `go.laravel.com v0.4.0`. Once the release branch passes the full matrix, the workflow publishes packages in dependency order at one product version.

Because the module lives in `go/`, the same commit carries `v0.5.0` and `go/v0.5.0`. Each release follows that pattern. See the [shared contribution guide](../../shared/contributing.md) and [support policy](../../shared/support-policy.md).

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
- How-to: [Contribute to Halogen](../../shared/contributing.md)
