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

Prepare a Go edition change with its domain example, tests and documentation. Read the repository's `AGENTS.md` and the `writing-halogen-go-packages` skill before editing. The [shared contribution guide](../../shared/contributing.md) covers the project's workflow.

## Find the code you need

Go runs in `go/`, and in each example app's directory, which is a module of its own; npm runs at the repository's root. The neutral contract and conformance data live beside both toolchains. Framework-specific frontend code belongs in the renderer; shared logic belongs in core.

| Path | Responsibility |
|---|---|
| `contract/v1` | The JSON Schema files of the schema, the page props, the records, the flash, the errors, the query string, uploads and broadcasts |
| `conformance/corpus` | The frozen schema corpus, which every renderer draws |
| `conformance/contract`, `conformance/vectors` | The contract's presence cases, and the expression and field-state cases that each evaluator agrees on |
| `conformance/parity` | Builder parity: the corpus files that each language's builders reproduce, and the cases a language doesn't build yet |
| `conformance/http` | HTTP cases that each language's Forge answers the same, and Shop's smoke cases in `smoke/` |
| `conformance/browser` | The browser suite: Playwright scenarios, accessibility and screenshot checks against a running Forge |
| `go` | The module `halogenhq.dev/halogen`: package `halogen`, the generic glue of the panel, its stack, routes, login and tenants, the resource, its capability interfaces, the places and runs of its actions, toasts and events, the interfaces of the optional stores, and the panel's root view in `views/` |
| `go/form`, `go/table`, `go/entries` | The builders of a resource's form, table and infolist |
| `go/action`, `go/widgets` | The actions, as types, with the built-in View, Edit and Delete, groups and URL and client actions, and the dashboard's and the resource pages' widgets. Like the builders, they never import the root package |
| `go/internal` | The engines that the panel and its builders share, a package each: the naming rule and the reserved segments (`names`), the probe that resolves a builder's field to its column (`bind`), the Content-Security-Policy (`csp`), the colors' shades (`palette`), the renderer's bundle and the asset modules (`bundle`, `assets`), the root view's first paint (`layout`), uploads (`upload`), the discussions' deliveries and the collaborative drafts (`discussion`, `drafts`), and what `halogentest` reads of a panel (`testhook`) |
| `go/schema` | The contract's types and its enums, such as `schema.OperationEdit`, tested against the copy of the contract that it embeds |
| `go/react` | The React renderer's package, `react.New()`, and its copy of the bundle in `dist/`, which CI builds and commits |
| `go/lang` | The `en` catalog, CI's copy of core's |
| `go/console` | `halogen:install`, `make:halogen-resource`, `make:halogen-action` and `make:halogen-user`, with their stubs |
| `go/halogentest` | The test kit: the contract's checks, the HTTP case runner, the action calls and their assertions, the write and security events' assertions, and builder parity in `parity/` |
| `go/examples/demo` | The Forge in Go: its domain and seed, and the HTTP cases' runner with its `known-missing.json` |
| `go/examples/shop` | Go Shop: the documentation's samples as regions of its files, its factories, the smoke cases' runner and the scene test |
| `go/tools` | The tools module: golangci-lint and govulncheck at pinned versions |
| `packages/core` | Framework-free types, logic, registry, custom-element contracts, styles and the English catalog, `lang/en.json` |
| `packages/react` | Renderer components, pages, layouts and hooks, built into its `dist/panel` |
| `packages/conformance` | Renderer suites over the schema corpus and the custom-element fixtures |
| `docs` | User documentation |
| `roadmap` | Phase specifications and design decisions |

## Run the Go checks [#run-the-rust-checks]

Use the Go toolchain that `go.mod`'s `go 1.27` selects, whose `gofmt` reads generic methods. The module embeds the renderer's bundle and the catalog, so `go/react/dist` and `go/lang/en.json` must hold their copies before anything compiles: the build workflow commits them after each merge to `main`, and [Leave the build output to CI](#leave-the-build-output-to-ci) makes them afresh from your checkout. Run the module's checks in `go/`, then the example apps' tests, which use SQLite in memory unless `DATABASE_URL` names a PostgreSQL database:

```shell
cd go
gofmt -l .
go vet ./...
go tool -modfile=tools/go.mod golangci-lint run ./...
go tool -modfile=tools/go.mod govulncheck ./...
go test ./...
cd examples/shop
go vet ./...
go test ./...
cd ../demo
go vet ./...
go test ./...
```

`go test ./...` in `go/` runs the contract's suite in `schema`, which validates and round-trips the corpus and the presence cases, and builder parity in `halogentest/parity`, which compares the declarations with frozen data. The Forge runs the HTTP cases, and its `known-missing.json` lists the cases it doesn't pass yet, with the phase that passes them; its runner runs those too and fails on a listed case that passes, so the list stays true. Shop runs the smoke cases and passes every one. A local `go.work` that uses the module and an app is fine and never committed. CI runs the module and both apps on SQLite and PostgreSQL against Laravel for Go's minimum that `go.mod` requires, its latest tag and its `0.x` branch.

## Run the frontend checks

Install the pinned Node toolchain and root lock file. Build before static checks that inspect the bundle. Checks cover neutrality, unused code, generated component props, formatting, catalogs and selector rules. Vitest runs core logic and renderer conformance.

```shell
npm ci
npm run build
npm run check
npm run types:check
npm test
```

## Leave the build output to CI

Build locally when testing frontend changes. CI copies `packages/react/dist/panel` into `go/react/dist` as real files, since a Go module's zip drops symbolic links, and `packages/core/lang/en.json` into `go/lang`. Restore those copies before committing; the build workflow commits them after merge.

| Command | Output |
|---|---|
| `npm run build` | `packages/react/dist/panel`, the panel's bundle, and the libraries of core, the renderer and conformance, which git ignores |
| `rm -rf go/react/dist && cp -R packages/react/dist/panel go/react/dist` | The bundle that `go/react` embeds |
| `cp packages/core/lang/en.json go/lang/en.json` | The catalog that `go/lang` embeds |

```shell
git restore --source=HEAD --staged --worktree -- go/react/dist go/lang/en.json
git clean -fdq -- go/react/dist go/lang/en.json
```

A contract edit is different: commit its copy under `go/schema/contract/v1` in the same change, with `rm -rf go/schema/contract/v1 && cp -R contract/v1 go/schema/contract/v1`. CI rejects differences.

## Review generated files

Commit generated types with their sources. The frozen corpus is expected data: add separate cases with checksums and builder-parity declarations rather than rewriting released values. A Go declaration of a parity case goes in `go/halogentest/parity`, and the case leaves Go's entry in `conformance/parity/known-missing.json` in the same change.

| Command or test | Output to review |
|---|---|
| `npm run contract:types --workspace @halogenhq/core`, which `npm run check` runs | `packages/core/src/contract.gen.ts`, generated from `contract/v1` |
| `go test ./halogentest/parity` in `go/` | Each built case against its frozen corpus file, and every case built or listed as known missing |

## Exercise the feature in The Forge

Place behavior where the magazine's domain needs it, in the Go Forge as in the Rust one. Shared backend behavior becomes an HTTP case acting as a seeded `Role`, which the Go Forge's runner answers once it leaves its `known-missing.json`; Go-specific behavior becomes a feature test in the Go Forge. Pure logic gets local unit tests. Async behavior needs a test-kit assertion on its framework fake, such as `halogentest.AssertWriteEvent` on Laravel for Go's `eventtest` fake.

Serve only checkout-owned processes on free ports from 8001 upward. Never use the maintainer's database or server. Keep expected conformance values grounded in the contract.

## Write the docs

Read the writing skill, outline and Shop inventory. Rewrite affected pages whole and keep each Go page's H2 and H3 headings its Rust page's. A Go sample is code of Go Shop between `//#region <id>` and `//#endregion <id>` markers, under the ID of the Rust sample it translates, which the page includes with `::include[<path>#<id>]`. Use language-neutral headings and share protocol and frontend facts in `docs/shared`.

| Sample | Go form |
|---|---|
| Application code | A region of the Go Shop file that holds it |
| Test | A region of a `_test.go` file of Go Shop, which `go test` runs |
| Code the compiler rejects | The compiler's output in a `text` fence, with the code named in the prose |
| An API that Go doesn't have | No Go page: the page stays in `docs/go/known-missing.json` with the phase that writes it |

The docs test reads every Go page and every region of Go Shop beside the Rust edition's. It is a test of Rust Shop, so run it in `rust/`:

```shell
(cd go/examples/shop && go vet ./... && go test ./...)
(cd rust && cargo test -p halogen-shop --test docs_pages)
```

A sample's ID is the name of its Rust region, which stays as the Rust page moves or adds samples, so Go Shop's regions keep theirs.

## Follow the conventions

Use one concept name across languages and the wire. Constructors are `NewX` in their area's package and return `*X`; builders chain through pointer receivers and take a pointer to the probe's field. Setters distinguish fixed values, operations, expressions, callbacks, abilities and sizes as `X`, `XOn`, `XWhen`, `XFunc`, `XFor` and `XFrom`, with `WithoutX` for an opt-out, and none takes a `bool`. A builder records its problems for `Register`, which joins them, and never panics. Format with `gofmt`, write a doc comment that starts with its name on every exported name, and keep `go vet` and golangci-lint clean. Schema props are camelCase, record attributes keep column names and queries use snake_case. Delete unused code and dependencies with the change that supersedes them.

## Release workflow

Keep one product version across packages and let the release workflow publish dependency-ordered artifacts after CI. From the release that completes Go parity, each release `vX.Y.Z` also tags the Go module `go/vX.Y.Z`, as Go's tags for a module in a subdirectory are named. Contributors prepare a focused branch and reviewable change; project-wide workflow and release policy live in the [shared contribution guide](../../shared/contributing.md) and [support policy](../../shared/support-policy.md).

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
- How-to: [Contribute to Halogen](../../shared/contributing.md)
