---
name: testing-halogen
description: Verify Halogen's Rust and Go packages and applications, the shared contract, HTTP cases, builder parity, renderer conformance, Shop samples and previews, Forge feature tests, Precognition, tenant isolation, async fakes and export failures. Use for CI checks, benchmark baselines, generated sources, browser scenarios in Chromium and WebKit on all four engines, accessibility, screenshots and local verification.
---

# Verifying Halogen

Start with the behavior that a user can observe. A shared HTTP rule belongs in a case that both editions run on the same seed. Put a language-specific feature test beside the magazine feature that uses it. Use a package fixture when the magazine has no place for the behavior. `AGENTS.md` defines where coverage belongs and when a test is warranted. For a change that affects the files a backend embeds, prepare the [build output](#build-output) before testing and keep it until the browser suite finishes.

Read the implementation and `docs/rust/testing/index.md` for Halogen's typed test kit, and `docs/rust/testing/reference.md` for every helper. For Rust framework APIs, load the installed `testing-laravel-rust-apps` skill: it covers `#[laravel::test]`, acting_as, factories, fakes, app.job and app.callback, and freeze_time. For Go, Laravel for Go's own testing guide (`docs/testing.md` in the `go.laravel.com` module) covers `laraveltest.New`, `RefreshDatabase`, `SeedOnce`, `ActingAs` and `webtest`, and `writing-halogen-go-packages` covers the module's test kit beside its code.

## Find the workspace

Both backends share the data in `conformance/`. Run each command from its toolchain's root unless the command names an example.

- `rust/` is the Cargo workspace: its manifest, `Cargo.lock`, the crates (`rust/halogen`, `rust/halogen-schema`, `rust/halogen-macros`, `rust/halogen-react`) and the apps (`rust/examples/demo`, The Forge, and `rust/examples/shop`, Shop). Every `cargo` command below runs in `rust/`.
- `go/` is the Go module `halogenhq.dev/halogen`: `schema` (the wire's types, with the contract's copy in `go/schema/contract/v1`), `halogentest` (the contract validator, the runners of the HTTP cases and builder parity, and the typed helpers), `react` (the React renderer, which embeds its bundle), `lang` (the catalog), the builders, and two nested modules: Shop's Go edition in `go/examples/shop` and The Forge's in `go/examples/demo`. Every `go` command below runs in `go/` unless it names an example's directory. The module needs Go 1.27, whose `encoding/json/v2` the wire's types are written on. Its lint and vulnerability tools are `tool` directives of `go/tools/go.mod`, run with `go tool -modfile=tools/go.mod`; no `go.work` is committed.
- The npm workspace's root is the repository's root, where every `npm` command runs unless a section names another directory.

The contract, the JSON Schema files that describe the wire, is `contract/v1`. `conformance/` holds the neutral test data that every language runs: the contract's presence cases (`contract/v1`), the frozen schema corpus (`corpus/v1`), the expression, field-state and wire-name cases (`vectors/`), builder parity (`parity/`), the HTTP cases (`http/`) and the browser suite (`browser/`). A published crate or Go module carries only its own directory, so each backend embeds copies: halogen-schema the contract in `rust/halogen-schema/contract/v1` and go/schema in `go/schema/contract/v1`, halogen core's catalog in `rust/halogen/resources/lang/en.json` and go/lang in `go/lang/en.json`, and halogen-react and go/react the renderer's bundle. The tests that read other neutral files read them where they live, by relative path.

## Select the test layer

| Layer | Sources and purpose | Command |
|---|---|---|
| Pure logic | Crate `#[cfg(test)]` modules, a module split into a directory keeping its tests in its `tests.rs`; Go `_test.go` files beside the package | `cargo test -p <crate> --lib <name>`; `go test ./<package>` |
| Rejected programs | halogen's and halogen-macros' trybuild fixtures under `tests/ui`; in Go, a misconfigured panel's joined boot error | `cargo test -p halogen -p halogen-macros --test ui`; `go test ./...` |
| Macro output | Each resource-macro emitter under `rust/halogen-macros/src/resource/`, with unit tests of the tokens it emits | `cargo test -p halogen-macros --lib resource::` |
| Renderer contract | halogen's `tests/renderer`, `custom_page_actions`, `dashboards` and the support fixture; the real bundle in halogen-react (`tests/conforms.rs`, `assert_renderer_conforms::<React>()`) and in go/react, served from its embedded copy with no Node; in Go, the root view against halogentest's fixture renderer | `cargo test -p halogen --test renderer`; `cargo test -p halogen-react --test conforms`; `go test ./react`, `go test .` |
| Package fixtures | Panel, tenant and extension rules and features with no honest Forge placement, as [Package fixtures](#package-fixtures-for-panels-tenancy-and-extensions) lists | `cargo test -p halogen --test <file>` |
| The contract | Ajv 8 in strict mode over `contract/v1`, the corpus with its scene props and the presence cases; the `jsonschema` crate over halogen-schema's copy and santhosh-tekuri/jsonschema over go/schema's, each with every document read into its type and written back as equal JSON | `npm test --workspace @halogenhq/conformance`; `cargo test -p halogen-schema --test contract`; `go test ./schema` |
| Generated wire types | json2ts writes core's `contract.gen.ts` from `contract/v1`, and core's `check` fails when it differs | `npm run contract:types --workspace @halogenhq/core`; the root `npm run check` |
| Builder parity | Each case of `conformance/parity/cases.json` built by its declaration and compared with its frozen corpus file: Rust's in `halogen/tests/parity`, Go's in `go/halogentest/parity`; the frozen checksums and query rules in halogen-schema | `cargo test -p halogen --test parity`; `go test ./halogentest/parity`; `cargo test -p halogen-schema` |
| Corpus rendering | The frozen corpus, which `@halogenhq/conformance` bundles, drawn through every supported version | `npm test --workspace @halogenhq/react -- corpus` |
| HTTP cases | `conformance/http`, run against The Forge by `rust/examples/demo/tests/conformance.rs` and by Go's Forge in `go/examples/demo/tests/conformance`, and Shop's smoke cases in `conformance/http/smoke`, run by `rust/examples/shop/tests/smoke.rs` through `halogen::testing::HttpCases` and by Go Shop's `go/examples/shop/tests/smoke` through `halogentest.ReadHTTPCases` | `cargo test -p halogen-demo --test conformance`; `cargo test -p halogen-shop --test smoke`; `go test ./tests/conformance` in `go/examples/demo`; `go test ./tests/smoke` in `go/examples/shop` |
| Custom elements | The framework-free element fixtures through runElements | `npm test --workspace @halogenhq/react -- corpus` |
| Docs structure | `halogen/tests/docs.rs`: navigation, metadata, links, fences and previews, attachment and the coverage map, the outline against the pages and sidebars, Go pages and headings against Rust's with `docs/go/known-missing.json`, Go samples as regions of Go Shop, and shared pages without server code | `cargo test -p halogen --test docs` |
| Docs compilation | Shop's library app and `src/docs` attachments, READMEs included; Go Shop's `docs/` packages and their tests | `cargo test -p halogen-shop --doc`, optionally filtered by `forms::TextInput`; `go vet ./...` and `go test ./docs/...` in `go/examples/shop` |
| Docs scenes | Shop's `build.rs` and test extraction and the committed previews; React's `src/previews.test.tsx`; Go Shop's scene test, which holds each Go sample to the Rust scene of its ID | `cargo test -p halogen-shop --test docs_previews`; `npm test --workspace @halogenhq/react -- previews`; `go test ./tests/scenes` in `go/examples/shop` |
| Domain features | `rust/examples/demo/tests/<area>`; `go/examples/demo/tests/<area>` for what The Forge in Go holds | `cargo test -p halogen-demo`, or an area with `--test posts`; `go test ./...` in `go/examples/demo`, or `./tests/posts` |
| Engine behavior | PostgreSQL, MySQL, MariaDB and SQLite: The Forge's feature tests on each engine's oldest and newest supported release, and the whole browser suite on each engine | Demo default Postgres, or `--no-default-features --features mysql` / `sqlite` with explicit DATABASE_URL; Go Shop and Go's Forge with `DATABASE_URL` set to `sqlite::memory:` or a PostgreSQL URL |
| Frontend | Core's Node Vitest, the renderer's jsdom Vitest, each workspace's tsc with the page-map proofs | The root `npm test`; `npm run types:check` |
| Static gates | Neutrality, Knip over the npm packages, the demo's, the Redirects plugin's and Shop's props types against their `.schema.json`, and the workspaces' checks; cargo-machete over the crates; go vet, golangci-lint and govulncheck over the Go module | The root `npm run check`; `cargo machete`; `go vet ./...`, `go tool -modfile=tools/go.mod golangci-lint run ./...`, `go tool -modfile=tools/go.mod govulncheck ./...` |
| Browser | `conformance/browser`: Playwright scenarios in Chromium, with the screenshots, the layout, axe and the joined controls in WebKit too, delivery and Linux-image visuals against a Forge | Run from `conformance/browser`, as [Browser scenarios](#browser-scenarios) says |

Use the root `npm ci` to install every workspace from the single lock file. The root `check` starts with neutrality and Knip, then `props:check`, which regenerates the demo's, the Redirects plugin's and Shop's `.schema.d.ts` with json2ts and fails on a difference, followed by each workspace's formatting and lint, strings, agent-attribute and replaced-library absence, registry and value checks and the browser suite's selector lint; it runs no Cargo or Go tool. The renderer's bundle and tree checks read `packages/react/dist/panel`, so run `npm run build` before `npm run check`. The root `types:check`, `test` and `build` call the workspaces' scripts; `--workspace <name>` scopes a targeted run.

cargo-machete is the crates' unused-dependency gate, installed once with `cargo install cargo-machete --locked` and run as `cargo machete` in `rust/`. It reads `[workspace.metadata.cargo-machete.renamed]` in `rust/Cargo.toml`, which names `laravel-rust`'s library `laravel`. CI's Rust job runs it at a pinned version. The Go module's tools are pinned by `go/tools/go.mod` and its `go.sum`; `go get -tool -modfile=tools/go.mod <module>@<version>` in `go/` moves one.

### Review generated output

Role snapshots (`rust/examples/demo/tests/snapshots/<slug>.<role>.json`) and docs scenes have generating tests. When one is stale, its test writes the result and fails. Review that diff, rerun the test and commit these generated sources with the change that produced them. The corpus and the HTTP cases have none: their expected values come from the contract and Halogen's rules, never from one language's output, so builder parity and both languages' HTTP case runners write no file. Go Shop's scene test writes nothing either: it reads Rust Shop's scenes.

Three files follow the contract and are committed in the same commit as any change to `contract/v1`:

- Core's `contract.gen.ts` is generated from the contract, never edited: run `contract:types` and commit it.
- halogen-schema's copy, `rust/halogen-schema/contract/v1`, is copied from the contract, never edited: run `rm -rf rust/halogen-schema/contract/v1 && cp -R contract/v1 rust/halogen-schema/contract/v1` at the repository's root and commit it. The Rust suite reads this copy, so copy before running `cargo test -p halogen-schema --test contract`.
- go/schema's copy, `go/schema/contract/v1`, is copied the same way, `rm -rf go/schema/contract/v1 && cp -R contract/v1 go/schema/contract/v1`, and the Go suite and every halogentest check read it through `schema.Contract()`. A change to the wire also changes go/schema's hand-written types, which the Go suite's round trip holds to the contract.

The `frontend` job of `.github/workflows/tests.yml` fails when either copy differs from the contract. The copies are sources that the change commits, not build output.

Keep released corpus checksums intact: a mismatch can signal a broken released contract. Extend a frozen version with separate case files, written from the contract, with appended checksum entries in `v1.sha256`, and map each file to its declaration in `conformance/parity/cases.json`. A language that doesn't build a case lists it in `conformance/parity/known-missing.json`, an entry of its `language`, the `declaration` and the `phase` that will build it. A difference that a language has on purpose is the case's `rust` or `go` field, whose `replace` maps JSON pointers to that language's values and whose `note` says why. The v1 additions include chart-widgets, file-upload-handling, filter-forms and layouts, list-items and modes, saved-views, table-pagination and query, and resource-names.

Bless trybuild's stderr with `TRYBUILD=overwrite` only on the toolchain of the minimum CI leg in `.github/workflows/tests.yml`, with the committed `rust/Cargo.lock`. Keep the compiler's and the framework's wording. The other legs set `HALOGEN_SKIP_COMPILE_FAIL=1`. A snapshot whose only change is a moved source path, after a module becomes a directory, is re-recorded on that toolchain with its message unchanged.

### Build output

Test with the bundle and catalog that match the source under test. The `halogen-react` crate and `go/react` embed the bundle, and `halogen` and `go/lang` embed the catalog.

| Source | Rust copy | Go copy |
|---|---|---|
| `packages/react/dist/panel` | `rust/halogen-react/dist` | `go/react/dist` |
| `packages/core/lang/en.json` | `rust/halogen/resources/lang/en.json` | `go/lang/en.json` |

The Forge's `rust/examples/demo/public/build` holds only its theme, `halogen/theme.css` from `build:theme`, and its asset module, `halogen-extensions.js` and `halogen/*.js` from `build:halogen`. CI alone commits the five outputs. Agent branches and pull requests leave them out.

#### Local tests

For a change to core, the renderer or the demo frontend, run the following at the repository root after `npm ci`. Compiling `go/react` and `go/lang` also requires the Go copies.

```shell
npm run build
rm -rf rust/halogen-react/dist go/react/dist rust/examples/demo/public/build
cp -R packages/react/dist/panel rust/halogen-react/dist
cp -R packages/react/dist/panel go/react/dist
cp packages/core/lang/en.json rust/halogen/resources/lang/en.json
cp packages/core/lang/en.json go/lang/en.json
rm -rf rust/examples/demo/public/build
npm --prefix rust/examples/demo run build:theme
npm --prefix rust/examples/demo run build:halogen
npm run check
```

For a Go change with unchanged frontend sources, you can also use the committed Rust copies. Start with an empty destination for the bundle so that the copy goes directly into `dist`.

```shell
rm -rf go/react/dist
cp -R rust/halogen-react/dist go/react/dist
cp rust/halogen/resources/lang/en.json go/lang/en.json
```

Rebuild the demo binary to embed the bundle or use `APP_DEBUG=true` to read it from disk. The renderer's `npm run watch --workspace @halogenhq/react` writes directly to `rust/halogen-react/dist`. Keep the local build through feature tests and the browser suite, as the integrator in `.claude/workflows/halogen-phase.js` does. Just before committing, restore the output and clean up added hashed chunks.

```shell
git restore --source=HEAD --staged --worktree -- rust/halogen-react/dist rust/halogen/resources/lang/en.json rust/examples/demo/public/build go/react/dist go/lang/en.json
git clean -fdq -- rust/halogen-react/dist rust/examples/demo/public/build go/react/dist go/lang/en.json
```

#### What CI tests

D8 requires every job of `tests`, `assets` and `bench` to pass on the pull request's latest commit. Keep job names unique across workflows, including the bench's `bench frontend` and matrix names such as `demo on MySQL 8.4` and `e2e on SQLite`. A workflow skipped by a path filter leaves a required check pending.

Both `.github/workflows/tests.yml` and `.github/workflows/bench.yml` build from the commit under test. Their `frontend` jobs run `npm ci` and `npm run build`, copy the bundle and catalog into both backends, then clear `rust/examples/demo/public/build` before running `build:theme` and `build:halogen`. The demo's Vite config preserves the output directory so the theme survives the asset build. Starting with an empty directory keeps obsolete chunks out.

| Artifact | Contents | Jobs that replace the committed output |
|---|---|---|
| `frontend-build` | Rust bundle and catalog copies and The Forge's theme and asset module | `tests` runs `rust`, `databases`, `plugin-template`, `skeleton`, `e2e` and `mcp-authorization-server`. The Rust benchmark runs in `bench`. |
| `go-copies` | Go bundle and catalog copies | `tests` runs `go` and `go-databases`. The Go benchmark runs in `go-bench`. |

The `frontend` job in `tests.yml` compares every copy with its source, including both copies of `contract/v1`.

tests.yml builds Rust with `CARGO_PROFILE_DEV_DEBUG=line-tables-only`, set for the whole workflow: backtraces keep their files and lines, while the workspace's test binaries leave out the full debug info that otherwise exhausts the runner's memory and disk at link time. The `rust` job runs on three legs, laravel-rust's minimum, its latest release and its `0.x` branch. The `databases` job runs The Forge's feature tests on each engine's oldest and newest supported release, PostgreSQL 15 and 19, MySQL 8.4 and 9.7 and MariaDB 10.11 and 12.3, and on SQLite. Each `cargo test` there passes `--no-fail-fast`, so one failing test binary leaves the others' results in the log; read the summary of failed targets at its end.

The `e2e` job runs the whole browser suite, the screenshots in both browsers and WebKit's layout scenarios included, against the Rust Forge built for each production engine: PostgreSQL 18, MySQL 8.4, MariaDB 11.8 and SQLite, the bench's releases. Every leg runs on an arm64 runner, whose Playwright image renders as the baselines were rendered, and compares with the same baselines. It installs only Chromium's headless shell on the runner, since WebKit runs in the image. A failed leg keeps its traces as the artifact `e2e-traces-<n>`, by the leg's place in the matrix from 0.

The `go` job runs with no Node. On each of three legs, Laravel for Go's minimum that `go/go.mod` requires, its latest tag and its `0.x` branch, it moves the module, Shop and The Forge to that Laravel for Go, then runs `go vet`, golangci-lint, govulncheck and `go test ./...` in `go/`, and the vet and tests of Shop (`go/examples/shop`) and of The Forge (`go/examples/demo`), each on SQLite and on a PostgreSQL service, The Forge in a database of its own.

The `go-databases` matrix covers the other PostgreSQL, MySQL and MariaDB releases on each framework leg. The `plugin-template` job generates a crate with a migration and an element from Shop, builds and tests it on SQLite outside the workspace and inspects its package contents.

The `assets` workflow runs `npm audit`, then `npm run build` before `npm run check`, `npm run types:check`, `npm test` and size-limit. It doesn't compare committed output with its sources.

The bench runs for every pull request, every push to `main` and on dispatch, at 10,000 and 1,000,000 rows on PostgreSQL 18, MySQL 8.4, MariaDB 11.8 and SQLite, and keeps each engine's JSON report as the artifact `bench-<engine>`. A pull request's leg reads main's newest report on its engine from a push or a dispatch whose bench on that engine passed, so a run that failed, or that a newer push cancelled, never stands as the baseline, and passes it to the bench as `BENCH_BASELINE`. When none of main's last 50 runs has one, the leg fails, unless the pull request carries the label `bench-without-baseline`, which a change that adds an engine needs. The label `accept-bench-regression` lets a change that means to cost more pass its regressions, and main's next report becomes the baseline.

#### What CI commits

The `build` workflow runs on pushes to `main` that touch the following paths. A change to the Rust binary's inputs can require a deployment with identical frontend output.

- The contract and frontend live under `contract/**`, `packages/core/**` and `packages/react/**`.
- The root files are `package.json`, `package-lock.json` and `.node-version`.
- The Rust workspace files are `rust/Cargo.toml` and `rust/Cargo.lock`. The crates are `rust/halogen/**`, `rust/halogen-macros/**`, `rust/halogen-react/**` and `rust/halogen-schema/**`.
- The workflow also watches all of `rust/examples/demo/**` and its own file, `.github/workflows/build.yml`.

The workflow checks out the latest commit on `main` with the `halogen-bot` GitHub App token. It builds and copies the bundle and catalog into both backends, checks each bundle, catalog and contract copy against its source, and builds the theme and asset module in a cleared `public/build`. If the output differs, it commits as `halogen-bot[bot]` and pushes with the same token. The message includes `[skip ci]`, so the push starts no workflow.

When `build` completes on `main`, `.github/workflows/demo.yml` runs `demo`. It deploys The Forge to [demo.halogenhq.dev](https://demo.halogenhq.dev) on success, including a build with no commit, and skips deployment on any other result. Both workflows can also run manually on `main`. The [halogenhq.dev](https://halogenhq.dev) website is built and deployed by hand outside this repository.

### Design tokens

Core's `tokens.test` measures D45's variables in Node across both themes, both densities and the coarse-pointer overrides. Text contrast is at least 4.5:1. Control boundaries, rings, strong borders, selected fills and chart marks meet 3:1 after opacity blending; decorative borders have no contrast minimum. It checks that compact sizes shrink consistently, that mouse targets reach 24px and coarse targets 44px. Layout checks cover the 16, 24 and 32px page padding, the 14rem column minimum, the 320px aside, 1280px content, the topbar and the layer order. Fix a failing token value rather than weaken an assertion.

## The contract

`contract/README.md` states the contract's rules. Three suites test it, over the same files, offline:

- `packages/conformance/src/contract.test.ts` compiles every file of `contract/v1` with Ajv 8 (`ajv/dist/2020`) and `ajv-formats` in strict mode, then validates every corpus case's parts, its scene props and every presence case.
- `rust/halogen-schema/tests/contract.rs` registers the files that halogen-schema embeds from its copy (`halogen_schema::contract`) with the `jsonschema` crate, validates the same documents, and reads each into its Rust type and writes it back. A corpus case's scene props are checked against the prop of the page props that holds them, through that page's Rust props type; a scene prop that no page holds fails the suite. A difference names the JSON pointer that is dropped, added or changed.
- `go/schema/contract_test.go` does the same in Go: `halogentest.Validate` checks each document with santhosh-tekuri/jsonschema against the files that go/schema embeds, registered under `schema.ContractBase` with no loader, and each one reads into its go/schema type with `encoding/json/v2` and writes back as equal JSON. `halogentest.CorpusParts` splits a corpus case into the parts that the contract describes, each with its definition, as the Rust suite does: a paginator is the list's records without them, and a query is merged over a first page with nothing searched, grouped or filtered.

halogentest compiles the contract once per test binary, in `loadContract` (`go/halogentest/contract.go`, a `sync.OnceValues`), and each definition once on first use. The first check of a package's tests pays for the compile, so a slow first test is the contract loading, not the code under test.

A presence case file names a definition (`ref`), a valid `document` of it and its `cases`: each field that may be absent or `null`, in the states `absent`, `null` and `value`. The files cover the page props and the shared props, and the nested definitions that hold such a field, such as `Panel` and `OptionForm`. Rust keeps the three apart with `Option<Option<T>>` and serde_with's `double_option`; Go keeps them apart with `schema.Nullable[T]` under `omitzero`, which writes nothing when absent and `null` when null. So a prop that a backend leaves out stays out and a `null` stays `null`. A field that gains a state gains its cases, its file when its definition has none, and its type in both backends in the same change; each suite names each definition's type, in Rust's `presence_round_trip` and Go's `presenceReader`, and fails on a definition without one.

go/schema types the built-in components and columns that its presence cases and the builders need, as `BuiltinComponent` and `BuiltinColumn` with their tag; a form, an infolist or a table holds the open `Component` and `Column`, whose props pass through as JSON, so every corpus case round-trips whatever built-ins it draws.

## Builder parity

Each case of `conformance/parity/cases.json` names a declaration and a frozen corpus file, which every language builds with its own builders and compares with the file, after the case's replacements for that language, naming the first JSON pointer that differs. Each language's coverage test fails on a case that it neither builds nor lists in `known-missing.json` for its language, a case that it both builds and lists, a built declaration that is no case, an entry without a phase, and a corpus file that no case maps. A corpus file comes with its case and a declaration in each language, or a known-missing entry with the phase that will build it, in the same change. Never change a frozen file to match a builder: a builder that stops building its cases breaks the released schema.

- Rust: `rust/halogen/tests/parity/main.rs` runs the cases, and `declarations.rs` maps each declaration's name to a function that builds it with the real builders, over the test's own fixture models, and returns the documents that the file holds. `every_case_is_built_or_known_missing` is its coverage test.
- Go: `go/halogentest/parity` holds Go's declarations as a `halogentest.Declarations` map, by declaration ID, of `func(t testing.TB) []any`, which returns the file's cases. `halogentest.ReadParity(t, "../../../conformance")` reads the cases and Go's known-missing entries; `AssertCoverage(t, declarations)` is the coverage test, and `AssertBuilds(t, declarations)` compares each build with its file and validates every part of every case it builds against the contract.

## HTTP cases

`conformance/http/<area>/<case>.json` describes requests that every language's Forge answers the same, in a format adapted from Filament's, by area: actions, authentication, exports, imports, lists, nested, notifications, pages, precognition, protected-state, relation-managers, security, tenancy, uploads, visits, widgets and writes, with Shop's in `smoke`. A case has a `description`, a `persona` (a variant of The Forge's `Role`, or none for a guest), and `steps`, each a `request` and the `response` expected. `case.schema.json` describes the format. A request takes its method, path, query, headers, the page it comes `from`, a JSON, form or file body, Inertia's headers (`inertia`, `version`, `partial` with its component and `only` or `except`), `followRedirects` and a `persona` of its own. A response states the status, headers (`null` for an absent one), the redirect's path, and for an Inertia page its component, props, flash and errors. `"$any"` matches any present value and `"$etc": true` lets an object hold keys that the case leaves out; every other value matches exactly. A difference that one language has on purpose is the response's `rust` or `go` field, a `replace` of JSON pointers with a `note`, and each runner refuses an accepted difference without one.

Each language's runner keeps a cookie jar per persona and sends every Inertia request with the asset version of the last page it read, unless the step names one, as the browser's client does. A GET with `inertia` is a visit, and so is a request with `followRedirects`, since the redirect it follows is one, so either needs a page read before it, and the runner refuses a case that starts with one: Inertia answers a visit without the current version with a `409`. The runner reads every page through the contract's checks (a full visit's props against its component's definition, a host's page against `HostPageProps`, a partial reload's props one at a time, the flash and the validation errors) and fails with the case, the step and each difference.

- Rust: `halogen::testing::HttpCases::read(directory)` reads a directory's cases and, with the `contract-checks` feature, validates each against `case.schema.json`; `case(name)` returns one, and `HttpCase::assert_passes(&app, act_as)` runs it. `act_as` turns a request and a persona into the request of that persona's member.
- Go: `halogentest.ReadHTTPCases(t, directory)` reads and validates the cases; `Names()` lists them, `Case(t, name)` returns one, and `HTTPCase.Run(t, client, actAs)` runs it against a `*laraveltest.Client`. Each persona gets its own browser from the client's `NewBrowser()`, which `actAs`, a `halogentest.ActAs`, logs in as the seeded staff member who first took the persona's role; `halogentest.ActAsFirst[U](t, ctx, column)` is that function for a seed whose users hold their role in a column. Every step goes to the host of the application's `APP_URL`, which a page's absolute URLs name, with the cookies of its persona's step before it. A full visit's page is read from its `data-page` script, an Inertia visit's from the JSON body.
- Go's `HTTPCases.RunEach(t, names, missing, open)` runs each case as a subtest through the client and `ActAs` that `open` returns for it, a client on the seed in a database of its own. `halogentest.ReadKnownMissing(t, path)` reads a runner's known-missing list: a listed case is skipped with its phase while it fails and fails its subtest once it passes, so the list shrinks as the backend catches up, and a listed name that isn't a case fails the run.

The Forge's `tests/conformance.rs` runs every case outside `smoke/` against one seed: its app seeds once with `seed_once(app::seeders::database)`, so record keys match the seed's, with a fixed `APP_KEY`, so that the seeded copy's encrypted columns decrypt in every run. It acts as the first staff member with the case's role, and `every_case_runs` fails when a case file has no test. The Forge in Go does the same in `go/examples/demo/tests/conformance`, through `tests.New`, The Forge's client on its seed with the same fixed key, `RunEach` and `ActAsFirst[models.User](t, ctx, "role")`, and lists each case it doesn't pass yet, with its phase, in `tests/conformance/known-missing.json`. Shop runs `smoke/` the same way in both languages: Rust Shop's `tests/smoke.rs`, and Go Shop's `tests/smoke`, seeded once with `laraveltest.SeedOnce` beside `RefreshDatabase`. A case states what the contract and Halogen's rules give, never what one language answered: write the expected values first, then run the case.

## Renderer contracts and conformance

`halogen::testing::assert_renderer_conforms::<R>()` holds a renderer crate to the renderer contract: an ID that is a plain name, this Halogen's `schema::VERSION`, a bundle with `app.js`, `app.css`, `fonts.css` and a Vite manifest that parses, every shared module's entry, Halogen's and the renderer's own, as a file of the bundle and an entry of the manifest, every page of `PageComponent::ALL` as a manifest entry under `Renderer::PAGES` with the renderer's `EXTENSION` whose file is in the bundle, a stub of each of the contract's names, and a stylesheet that is a file of its npm package. halogen-react's `tests/conforms.rs` runs it over the real bundle. A page file that moves or is renamed fails it with ``its manifest has no entry `src/pages/<name>.tsx`, of the page `Halogen/<name>` ``, since the root view preloads each page's chunks by that key.

The test-only fixture at `rust/halogen/tests/support/renderer` covers neutral panel roots, import maps, vendor delivery and the root view's preloads. It checks the refusal without a renderer, incompatible schemas and missing files, custom-page header actions and a home that isn't a dashboard. Keep it aligned with the renderer contract.

In Go, `halogentest.NewFixtureRenderer()` is the same kind of fixture: a static bundle with an empty module for each file and shared entry, a stylesheet and a manifest, served under `/vendor/halogen-fixture/`. A test of the module that draws no page lists it where an application lists its renderer, which proves that the panel assumes nothing of a framework; the root view's tests (`go/views_test.go`) and the locale tests use it. It is never offered to hosts. `go/react/react_test.go`, package `react_test`, registers the real renderer in a laraveltest application and proves, with no Node, that its embedded bundle is served under `/vendor/halogen-react/`, that its hashed chunks are cached for good with no `?id=`, that its stylesheet is a file of the package, that the panel preloads the chunks that the entry imports, and that every module of the import map, Halogen's half (`react.HalogenModules`) and React's, is an entry of the bundle's manifest that the application serves.

The framework-free runCorpus and runElements accept a renderer's mount bindings. React's `corpus.test.tsx` uses scenePage and SceneView for real forms, infolists, lists and relation tables, widgets, render hooks and custom-page actions. Testing Library's DOM events drive the suites, which reject console errors and WCAG 2.2 A and AA axe violations.

A chart needs its initial size under jsdom. Disable `ResizeObserver` only for chart scenes in the corpus. A table widget observes its scroll edges and needs the observer. Wait for each suspended client table before reading rows or operating its controls.

Select elements by role, label and text. Use a data-halogen hook with whole-text assertions only when the hook is itself the contract, such as the chart labels. The corpus checks reject other query kinds. runCorpus keeps the supported versions and N-1 behavior and compares lucide with LUCIDE_VERSION. runElements covers naming, properties, change, blur and live state, column and entry values, widget and hook props and a page's layout and header actions. Shell, tenant and navigation props need renderer or browser coverage outside the content corpus.

Wait for lazy controls, layouts, actions, entries and table parts before synchronous queries, in both cold and warm runs. Put renderer-specific behavior in Vitest. The neutral crates, the Go module outside `go/react` and `go/examples`, and the neutral packages can't name react, tsx, jsx, vue or svelte in tests, messages or manifests, or depend on their adapters. Keep fixture names neutral and the root neutrality gates intact.

## Shop samples and docs previews

Shop (`rust/examples/shop`, library `app`) compiles the guide's and the READMEs' samples, which it reads from `docs/rust/` and the READMEs at the repository's root. The Forge supplies feature tests and has no library docs harness. Load `writing-halogen-docs` and its Shop reference for domain data, sample conventions and whole-page writing. Application fences use `rust,standalone_crate` with a hidden `# use app::*;` and an item-only hidden main. Test fences use `rust,no_run,test_harness` with app imports. An API that isn't built yet uses `rust,ignore`, backed by an unfinished roadmap phase. A sample's model is a plain `#[model]` struct: Halogen's builders take every model's columns, so a sample declares no line beside it. Shared pages hold no Rust or Go, so they have no Shop attachment and no preview.

The structural test checks the allowed and required front matter, non-empty pages, navigation, links, anchors, rejected prose, title, description and preview-alt words, fence languages and attributes, coverage links and Shop attachments. Its edition checks hold the outline, the pages and the sidebars to each other, every Rust page to a Go page or an entry of `docs/go/known-missing.json` with a phase that isn't done, a Go page's H2 and H3 anchors to its Rust page's in order, each Go include to a region of a Go Shop file, and the shared pages to no Rust or Go fence. Shop's doctests check compilation, and `-- --list` confirms that rustdoc collected a sample at its source line.

A fence requests a preview with `{preview="<alt>"}`; `title` can share those braces after the language. Each key occurs once, and no other key is accepted. Values contain neither double quotes nor backslashes, escapes included: an embedded quote can make rustdoc leave a sample out silently. A preview needs non-empty alt text, a compiled `rust,standalone_crate` sample and a committed scene. `compile_fail` can't have a preview. The Rust edition's sections with previews are forms, layouts, tables, infolists, actions, widgets, resources and notifications. Front matter has no page-level preview key.

### Go Shop's samples and scenes

Go Shop, `go/examples/shop`, is the same store in Go. A Go page's samples are regions of its files, between `//#region <section>/<page>/<n>` and `//#endregion`, under `docs/<section>/<page>/`, a package per directory (`admin`, `tests`), and a region takes the ID of the Rust fence it stands beside. Its `go vet` and `go test ./...` compile every sample and run its tests' samples, and the smoke cases run against it.

`tests/scenes/scenes_test.go` holds each Go sample whose Rust fence has a preview to the Rust scene of the same ID in `rust/examples/shop/previews`, which stands for both editions:

- `scenes` maps a form, table or record action sample's ID to the resource that builds it; `TestEachPreviewedSampleDrawsItsRustScene` boots it and compares its declared form, table or record actions with the scene's part as JSON.
- `pages` maps a resource page sample's ID, such as `resources/edit-page/7`, to its resource and the URL of the page that the scene shows; `TestEachPreviewedPageDrawsItsRustScene` boots Shop with that resource and the React renderer on its seed, reads the page as the admin, and compares the page's resource and header actions with the scene's.
- `TestEachRegionWithARustSceneHasOne` fails when a region of Go Shop names an ID that has a Rust scene and neither map holds it.

A difference that the Rust scene shows and Go doesn't build is a gap of the Go edition, recorded with its phase, never a sample bent to match.

### Extraction and scene generation

`rust/examples/shop/build.rs` parses pages with pulldown-cmark and numbers every fenced block from 1. Scene names are `<section>/<page>/<n>`: the text-input page's third fence is `forms/text-input/3`, whatever previews come before it. Removing or adding a fence before a marked sample renumbers its scene, so a rewrite keeps the page's fences in place or regenerates its scenes, and moves Go Shop's regions with them. Extraction restores hidden rustdoc lines (`# `, a lone `#`, an escaped `##`). syn reads the builder into OUT_DIR modules, which `rust/examples/shop/tests/docs_previews.rs` includes and compiles. Scene functions call the sample's builder.

Each section's Kind decides extraction and record state:

- Forms, lists and infolists accept a matching resource builder, a free form, table or infolist builder, or a component expression in main. Lists accept any resource. Free table and infolist builders and column and entry expressions receive a generated resource with the model's Shop policy, so relations resolve. A free builder's return type names the model; an expression uses its first `Model::column` path.
- Forms show the first sample record on Edit after format_states, or an empty Create for a locally declared Input struct. Infolists show the first record and repeatable View states. Lists show every record, except that a sample which shows an empty state uses none.
- Actions use the first `Action<R>` or `ResourceAction<R>` implementation. The real runner opens its modal or confirmation. Record actions use the last sample record, an open Shop order; resource actions use the list's header.
- Widget free functions return database-free stats overview, stat or array, or chart content, supported Result wrappers included. Resources read a resource impl and choose View, Edit, Create or Index from the infolist and header builders or the docs page. View uses the first record; Edit the last.
- Notifications extract the first `Notification::new` chain before send, send_to_database or broadcast. Literal builders work. Referenced plain string, integer and bool parameters get defaults; computed locals, record and user parameters and self get no value. A toast is serialized without delivery.

Sample implementations provide seed-derived records, loaded options and relationship labels by path. Repeater and builder paths include items.product_id and page.product.product_id. Repeatable entries wrap items as `{ "values": …, "urls": {} }`.

For record scenes, list_state applies the default sort and later levels, grouping, default filters and the requested tab badge counts. chosen_query provides an illustrative user sort or group. Prepared records use key tiebreaks, and groups and counts arrive as server props. Explicit implementations handle date groups and scene-specific query-filter and tab predicates. Keep them faithful to the samples: the frame makes neither database queries nor server visits.

```shell
cargo test -p halogen-shop --test docs_previews
```

Scene comparison is a semantic JSON comparison. The test writes missing or changed scenes under `rust/examples/shop/previews`, removes obsolete files and fails on drift. Its `missing` check walks named fields, columns and entries through layouts against the top-level record keys, using the Edit or View record or the first list record. Named containers own nested values: inspect their items and later list rows yourself. Empty lists and Create forms, action inputs, widgets and notification toasts skip this value check. Add missing values to the model's Sample; don't change the docs builder to hide them.

Review generated and deleted scenes, correct the sample data and rerun cleanly. Commit scenes with their pages. Serialization can't prove appearance, callbacks or server interaction. Record-dependent `computed`, `default_with` and `icon_with` closures don't run. An Edit default can't show Create behavior, and expressions need the fields they read in the form. Leave out a preview marker when its option can't appear. A different illustrative sample needs a whole page rewrite.

### Renderer checks and screenshots

```shell
npm test --workspace @halogenhq/react -- previews
```

`packages/react/src/previews.test.tsx` eagerly loads the committed scenes and requires at least one. It mounts each through scenePage and SceneView in `preview/scene.tsx`, the binding that conformance and the frame share. After waiting for lazy content and non-empty body text, it rejects unknown components and console errors. Widget scenes disable ResizeObserver to give Recharts its initial jsdom size. A lone icon supplies no text for the wait.

Use `preview/client.ts` for both the frame and the test. It answers select requests from the scene options and an `actionModal` partial reload from the record action's footer actions. Verify the open dialog's buttons and fields, including the restock action. An unsupported request must still fail as it would offline.

Toast tests stub `scrollHeight` and `offsetHeight` and a ResizeObserver that reports its targets on observation and on request. They prove that the scene's box uses the content's height while the toast enters and follows later changes to the content's parts, font loading and narrower frames included.

The `atRest` tests exercise `preview/rest.ts` with stubbed animation frames, fonts, `getAnimations` and the loading count. They exercise successive loading, font and finite-animation waits and ignore endless spinners. A mounted toast scene holds back `toast()` with a `vi.mock` of `@/lib/toast`, standing for delayed icon and actions code, to verify that rest awaits the toast. `src/components/suspense.test.tsx` checks that a boundary from `@/components/suspense` counts as loading from the fallback to the content. Browser geometry and the alt text's accuracy need separate inspection.

Build the frame with `npm run build:preview --workspace @halogenhq/react -- --outDir <folder>`. Inspect `?scene=<section>/<page>/<n>` in both appearances at the site's poster and reserved-height widths: 286px below `md`, 433px from `md` to `xl`, and 661px from `xl`. The widest docs column is 898px.

Wait for `{ halogenPreview: { ready: true } }` before capturing. Opened alone, the frame is its own parent, and a window `message` listener receives this post. Ready needs a committed first render and a drawn frame without pending content, fonts or finite animations. Pending content includes Suspense fallbacks, icon placeholders and toasts that await code; a toast's entry is a finite animation. Size the screenshot to the document height that ResizeObserver reports, and remeasure after width changes. An arbitrarily tall viewport misplaces edge-fixed dialogs and toasts. Action and notification scenes reserve the measured overlay or stack height, and the frame clears the shell's full-window minimum.

Treat a height change after ready without input as a scene defect: the website has reserved the resting height. Investigate with `vite preview --config vite.preview.config.ts --outDir <folder>` on a free port. Use Playwright's `page.route` to delay chunks and fonts such as `notification-actions-*.js` and `*.woff2`, and record the protocol's messages. At `ready`, the scene must be drawn and send no later height message without input.

Check alt text against the rendered labels, values, icons, colours, disabled states, density and nesting. Toast previews persist at the default bottom-end placement and can't show expiry. An option that needs a 48rem or 56rem container or the `md` viewport appears at best in the widest docs columns, never in the 286, 433 or 661px posters; give it no preview marker. The docs skill owns authoring; the frontend skill owns the frame's protocol.

## Package fixtures for panels, tenancy and extensions

Fixture users implement Authenticatable and a UserProvider that returns nobody; acting_as authenticates requests. The constant FORGE and ANVIL tenants implement RouteModel, RouteParam, HasKey and Tenant. Store-resource fixtures use in-memory container stores and the resource macro. `halogen` names no database driver: its tests build with the PostgreSQL driver feature that its dev-dependencies enable, as a host's driver feature completes it.

| Fixture | Rule |
|---|---|
| panels | Distinct PanelId types with one user type, handlers, url_in and page registration; a second panel through panel::<Write>() |
| actions_in_panels | Action placement per panel, 404 outside registration, both runs in one typed-kit test |
| tenancy | 404 for a missing or non-member tenant, the default redirect and a waiting member's registration and 403 |
| tenant_domain | Explicit tenant hosts, absolute redirects and panel-owned APP_URL pages |
| billing | The subscribed Forge against the unsubscribed Anvil |
| discussions_in_panels, activity_log_tenants | Tenant-keyed storage, delivery and access, and the activity context |
| tenant_isolation | Isolation and ownership helpers on scoped stores, and should_panic for an omitted tenancy::key |
| guest_access, accounts | A panel opened to guests, a security opt-out; registration and the social login's boot misuse |
| schema_pages, store_resources | A schema page's heading, widgets and `TableSource` table; a resource over a record store |
| dashboards, custom_page_actions, clusters | A home that isn't a dashboard and the dashboards that the boot refuses; a custom page's typed header actions; a custom page and a dashboard in a cluster |
| resources_with, authorize_with | `Panel::resources_with`'s actions and column on every resource under each policy; `Panel::authorize_with`'s hooks before the policy |
| plugin_providers, plugin_settings, themes | Provider contracts a host or plugin fills; what a plugin adds to the panel's settings; theme presets served and linked in order |

StoredRecords reads what is stored past every scope. Halogen implements it, with HasKey, for every `laravel::model::Model`, reading the model's table on its connection; the fixtures' constant tenants and store rows, which aren't models, implement both by hand. Choose the tenancy with app.halogen().tenant(&FORGE) or an explicit URL. Inertia visits send x-inertia and page().version to avoid a 409. Page-returning writes use submitted_from; JSON requests accept application/json. Before assert_notified, follow redirect-flashed toasts with cookies to a Halogen page.

An extension tests itself without a host. A plugin crate checks its contract with `assert_plugin_conforms::<U, P, R>()`, or `assert_plugin_conforms_in::<P, R, _, _>(panel)` for a panel of its own, and runs its feature tests in `plugin_app(base_path, panel)` as a `FixtureUser`, on `sqlite::memory:`. A theme crate checks its theme with `assert_theme_conforms::<T, R>()`.

## Domain tests in The Forge

Test magazine behavior in `rust/examples/demo/tests/<area>` on the record that needs it, and in `go/examples/demo/tests/<area>` for what The Forge in Go holds. Keep each README's inventories of personas, logins, layout, coverage and the typed helpers' first uses aligned. Use `halogen-components` for placement. Test-local resources model misuse, hostile configuration, races or security opt-outs. A feature without an honest placement uses a crate fixture; TableSource's pure logic also uses `source.rs` unit tests.

Each Rust area is a test crate with main and topic files and support: posts, comments, taxonomy, events, audience, media, staff, activity, pages, panel, tenancy, portal and smoke, beside `conformance.rs` and `install.rs`. Each Go area is a package of `go/examples/demo/tests` (panel, posts, taxonomy, staff, audience, events, pages, smoke and conformance), with The Forge's client in `tests.New`.

| Area | Coverage |
|---|---|
| tenancy | Every title-owned resource's isolation, membership, forged ownership and related keys, and title-aware background work |
| portal | The magazine's login, drafts, signup, waiting state, title switch and SubmitForReview across panels |
| posts/uploads, events/slides | Cover and content images and meetup slides |
| events/speakers, audience/issues | Nested headshots and sponsor logos |
| posts/table | Weekly groups, multi-sort, tabs, custom reading time and query filters |
| comments/queue | The moderator zone's day groups and cursor scroll |
| audience/subscribers | Column searches, builder segments, paging, matching-record exclusion and the queued unsubscribe, on a lazily loaded table |
| taxonomy/categories | Client sorting and search |
| posts and comments saved_views | Shared, private and default views scoped by title |
| posts and audience export and import | File and row workflows |
| pages dashboard and calendar | The dashboard and handlers in both panels |
| panel boot_check and doctor | The nullable cursor's refusal and index requirements |

Run assert_resource_smoke for the allowed roles and assert the denied roles, and in Go `halogentest.AssertResourceSmoke` in `tests/smoke`. Install tests run the generators on fixtures, renderer, theme and panel generation included. The Redirects plugin's tests use assert_plugin_conforms with its custom-element notice across renderers. Add resources and helpers to the smoke coverage and the README's maps.

Every Rust area includes `#[path = "../support/mod.rs"] mod support;`. Support provides forge and anvil, verified MFA staff, the Masthead role matrices, ActingAsStaff for requests, form actions and state, the challenge constants and execution, the draft, pending_comment and new_post defaults, query listening and failing notification storage.

### Context and deterministic records

Staff requests use tenant(&forge) at /admin/forge. Non-admin Anvil users need membership; admins reach every title. Login, the challenge, confirmation and ending impersonation stay at /admin. Give owned records an explicit publication or recycle the forge factories, so nested factories share it; an isolated factory otherwise creates another title and can leave the expected list empty. A Go test that reads a record by slug names its title too, since The Anvil has sections and tags of the same slugs and PostgreSQL returns rows in no fixed order.

Enter `app.halogen::<User>().tenant(&forge).scope(async || ..)` for direct resource methods, resource, page and action URLs, and QueuedImport::store outside requests. export_rows, export_rows_with and import_row enter the TestPanel's context themselves. Workplace restores the panel, the tenant and the write origin for jobs, callbacks and workflow steps; app.job, app.callback, run_import_workflow and deliver_discussion_notification need no extra scope. Host jobs inherit the hidden context. The admin smoke uses the default tenant with recycled records and panics if that default is absent.

Give every owned resource assert_tenant_isolation against a foreign row and assert_tenant_owns against forged ownership and related IDs. The ownership helpers clear filters and cover a tab, default-hidden rows included. Explain the shared without_tenant_scope omissions in the coverage map: staff, meetups, venues, agenda items and redirects. Portal tests use panel::<Write>().tenant(&forge), Vietnamese and acting_as without MFA. Run shared actions in both panels, test denial outside registration, and keep saved views and widget caches tenant-specific.

Set `DATABASE_URL` explicitly: a PostgreSQL URL; `mysql://` or `mariadb://` with the `mysql` feature; or, with the `sqlite` feature, a SQLite file such as `sqlite:///tmp/halogen_demo.sqlite?mode=rwc`, as production runs it and as CI's SQLite leg does. refresh_database leaves the named database alone: on a database server it creates a database per test, so the user needs permission to create databases, and on SQLite it gives each test in parallel a numbered copy of the file beside it (laravel-rust 0.3.0, U31). MySQL and MariaDB skip the posts' full-text tests, since InnoDB indexes committed rows while the tests run inside transactions (U49). Check NULL-last ordering, MySQL and MariaDB accent and case folding and SQLite's ASCII case folding (D41). Cover SQL date buckets and grouping, cursors and views on every engine. Explicit searched email values prevent accidental factory matches. Go's `RefreshDatabase` likewise borrows numbered copies beside the database that `DATABASE_URL` names, and gives each client its own in-memory database on SQLite; a local PostgreSQL run names a database of its own, never one that another run or the maintainer uses.

Freeze time around windowed throttles. The sixty-per-minute upload test makes 61 requests within one frozen minute. Set the panel's and the viewer's zones explicitly: The Forge defaults to Asia/Ho_Chi_Minh, and the date-group tests cover Hanoi and Berlin.

### Requests and assertions

Use typed requests: `tenant(&forge).index::<PostResource>()`, `FormData::new().set(Post::title, ..)` and `call_page_action::<SettingsPage, PurgeCache>(())`. The framework's assert_inertia().component looks under the host's resources/js/pages and doesn't fit panel pages.

Use `in_cluster::<C>()` for a resource or page placed in a cluster at registration. Use `column_options` for a relationship cell's search. Give `versions` the record's original JSON value. A cell sends that value directly and action requests convert it to text. Check the component before asserting a prop is missing, since an error page can omit it too.

Typed sort and filter requests use sort, filter, sort_relationship and filter_relationship. Renamed and query filters use filter_named; computed columns use sort_computed. Multi-sort, groups, tabs, column searches and cursors use query pairs. Custom form and query-builder filters encode nested JSON constraint, operator and value keys and .inverse. Encode Or positions as keyed objects, so arrays don't collapse into []. Assert cursor scroll and merge metadata and client props that hold every record. The matching bulk helpers take all-match or except keys.

save_view takes a SavedViewChoice with name, default, shared and layout; update_view takes SavedViewChanges; delete_view takes an id. Writes redirect back to lists, and another owner's view answers 404. A partial reload that a test sends itself, such as a default view's, a widget's deferred load or a forced reload, carries the X-Inertia, version, partial component and partial data headers. Request form, filter and page options through their helpers and assert the tenant scope. Live-state helpers set typed fields and assert_set and assert_not_set, with the Edit record's context.

A write that takes Precognition authorizes and validates its input and writes nothing. Turn any write's request into one with `precognitive()`, or `precognitive_only(columns)` to validate only those fields as `Precognition-Validate-Only` names them, then assert `assert_precognition_valid()` (a `204` with `Precognition-Success: true`) or `assert_precognition_invalid(fields)` (a `422` with errors on those fields). The neutral answers are HTTP cases in `conformance/http/precognition`.

Send staff multipart uploads to /admin/forge/uploads with JSON accepted, the resource and field, and an optional record and action, or the page, a record page's path on its record included. Fake images and local or public storage, carry cookies, then save the returned tokens, nested paths included. Pending files sit in halogen-tmp. Export helpers choose columns, format and keys; import helpers take text, bytes or workbooks and mappings. Row helpers test transforms without queues or files. submitted_from gives redirect error bags; other errors are 422 JSON. Denials come from roles, membership and records, never emails.

assert_halogen reads a full visit's page, and assert_halogen_partial_reload the response to a partial reload that the test sent with the partial headers, as a relation manager's `reload(version)` and the hand-built widget, dashboard and View reloads are. Both decode the known PageComponent props into Rust types and reject unknown fields. A list whose table is `lazy_loaded` paints without its records and asks for them right after: call `load_table().await` on its page before asserting on its records, which reloads the deferred `records` beside the props the page had, and leaves a list that already holds its records as it is. With halogen's `contract-checks` feature, which The Forge and Shop enable in their dev-dependencies and `halogen:install` writes into a host's, they also validate the page against the contract: a full visit's props against its component's whole definition (a host's page against `HostPageProps`), a partial reload's props one at a time against it, its validation errors and its flash, and the JSON that the global search and form-state helpers read. A page's own reload_only, load_table and widget_data reload over the page they reload, checking the merged props as that page was read. A failure names the test, the page, how it was read, each error's JSON pointer and the contract's rule, so a full visit that fails on its missing shared props points at assert_halogen_partial_reload. A unit test of the kit that reads a partial page builds it unchecked. The assertions live in `rust/halogen/src/testing/page/`, a file for each part of a page they read: tables, forms, entries, actions, toasts and widgets, with the shared ones in its `mod.rs`. Prefer resource-typed assertions, action visibility, disabled, label and halt checks, widget visibility and data, and saved_views, saved_view and missing. Use equals, has_count and missing for unsupported custom, shared, query, group, filter and scroll props. Role snapshots pin forms and tables. Diagnose the status, message, component and URL before props: a 404 often means non-membership or a foreign title's row.

In Go, halogentest checks every page, partial reload, flash and JSON response it reads against the contract, with no feature to turn on. `halogentest.ResourceAt(url)` is a resource's list by its URL, such as `/admin/forge/posts`, whose `Store`, `Update`, `FormState` and `FormAction(name, state)` send JSON as the browser's forms do, and `SubmittedFrom(t, page)` sends them as Inertia visits from a page, whose validation errors land in that page's props for `FormPage.AssertHasFormErrors`. `ReadFormPage` reads a create or edit page for the field assertions (`AssertFormFieldExists`, `Hidden`, `Disabled`, `ReadOnly` and the rest), `ReadRelationManager` a manager's table, `CallAction`, `CallBulkAction` and `CallResourceAction` run actions, `AssertNotified` reads the flashed toasts, and `AssertCustomProps(t, component, schema, props...)` checks a custom field's, column's, entry's or render hook's props against its `<name>.schema.json`.

### Asynchronous work

D35 requires a fake-based assertion with every async feature: write and security events, database and broadcast notifications, record broadcasts, queued actions and bulk batches, a relation manager's queued runs (`queued_relation_manager_run`), exports, workflow-started or stepwise imports, discussion notifications and mail, and the panel-scoped activity's presence or absence. In Go, `halogentest.AssertWriteEvent`, `AssertSecurityEvent` and `AssertActionEvent` read Laravel for Go's `eventtest` fake.

On the synchronous queue an import runs its workflow, batch and chunk jobs inline. The generated import in `halogen-macros/src/import.rs` starts the workflow inside `laravel::task::spawn` and awaits both the task and its result. This keeps HTTP frames off the workflow stack while preserving completion and errors. Exercise that path with the real sync queue as well as the fake.

Keep large write futures behind `macro_support::boxed` where the generated store, update, batch, chunk and row writes use it. Resolve resource slugs once when registering listeners, as Redirects does. For an overflow, inspect the test binary in lldb. A lower `RUST_MIN_STACK` can measure depth against the default 2 MiB. Raising it would hide the failure. U64 tracks task isolation in the framework.

An export request queues its planning job. Before reading keys in list order, the plan checks panel access, tenant membership and the policy's `view_any` again, then `export`. Keys freeze on the files disk in ranges of at most 10,000 (`halogen::export::RANGE_ROWS`). The plan queues one batch job per range and its callback, and runs for at most `halogen::export::PLAN_TIMEOUT` (30 minutes). A permanent denial, a timeout or a storage failure calls its `failed` hook, which sends the initiator the **Export failed** database notification and deletes the frozen ranges. A failed batch sends the same notification.

Under queue::fake, retrieve `queued_export_plan::<R, _>()` and run it with app.job before assert_export_queued or queued_export can find the batch. Retrieve queued_export and queued_run jobs and callbacks and run app.job and app.callback one step at a time, changing records or access between steps. Without the fake, the sync queue runs the plan, the batch and the callback during the request; inspect the file and the notification.

`rust/examples/demo/tests/posts/export.rs` and `rust/examples/demo/tests/audience/export.rs` run recorded plans through `queued_export_plan`. The audience tests move a moderator to the editors' desk before planning, then assert the failure, no batch and no written keys. The permanent-failure coverage asserts **Export failed** and the frozen keys' deletion.

Use typed global_search assertions with role-specific results. acting_as bypasses MFA; the staff helpers or with_multi_factor_challenge_passed satisfy it. Exercise challenges with frozen time and app_authentication_code or the mail fake's email_authentication_code.

## Browser scenarios

The browser suite is `conformance/browser`; The Forge's README describes its setup and builds. `HALOGEN_BACKEND` chooses the Forge it serves, `rust` by default, through `backend.ts`, which names that Forge's app directory, console binary and translation catalogs. Set APP_KEY (absence returns 400), an explicit run-owned DATABASE_URL and a free E2E_PORT from 8001 upward. Build the Forge for the engine that DATABASE_URL names, `--no-default-features --features mysql` or `sqlite` beside PostgreSQL's default, as each leg of CI's `e2e` job does; on SQLite, name a file with WAL journaling (`?mode=rwc&journal_mode=wal`), as the SQLite leg does. Missing DATABASE_URL is refused to protect .env's database. Config runs migrate:fresh --seed --force, serves with sync queue and no Node on PATH, and logs mail links to SERVER_LOG. BASE_URL selects an existing seeded server with a matching log. Use the local frontend build described above and either rebuild the demo binary or set APP_DEBUG=true.

Every scenario passes on every engine. Where an engine decides an order, as a collation orders titles that differ in a space or punctuation, the scenario accepts each engine's order, as posts-table.spec.ts's alphabetical check does, rather than one engine's result.

Each renderer has four projects, all named by its ID, on its own port: renderers take successive ports. They run in order. visual.spec.ts runs first in Chromium and then in WebKit, both inside the matching Playwright Linux Docker image, whose run-server the config starts 1000 ports above the demo and which launches the browser that a project names. Every other scenario then runs in the local Chromium. Last, reflow.spec.ts, accessibility.spec.ts and joined-controls.spec.ts run in the image's WebKit, since the host and CI install Chromium alone. Docker must be running. arm64 baselines match Apple silicon and CI. Chromium's images sit in `__screenshots__/{projectName}` and WebKit's in `__screenshots__/{projectName}-webkit`. `--project=react` selects every React project without consuming later file arguments; visual.spec.ts selects the visuals in both browsers. Mark implementation-specific cases @react and exclude foreign renderer tags elsewhere. Untagged behavior, axe, public hooks and custom elements run everywhere. Support gives vendor paths their renderer ID.

A scenario that runs in WebKit holds WebKit to the same rule, and a step that WebKit takes another way branches on the `browserName` fixture rather than being skipped. WebKit knows no `clipboard-write` permission and writes to the clipboard on a click without one, so the toast scene grants it `clipboard-read` alone. `(pointer: coarse)` matches under `isMobile` and `hasTouch`, so the 44px checks hold there too.

Use getByRole, getByLabel and getByText. data-halogen selectors are allowed only for the hook's contract; raw CSS, tag, data-slot and lucide selectors are prohibited. The suite's oxlint enforces no-raw-locators with an explicit public-hook allowlist. Extend it only for a warranted contract and never disable it per file. Share the navigation, toast, records, columnHeaders and cards helpers. Read a computed style through `evaluate` on a located element.

### Visual coverage

Capture untouched seed data before mutations in both themes: touch widths 390 and 768, mouse widths 1024, 1280, 1440 and 1920, and compact at 1440. Cover auth, the dashboard and the topbar; cards, list and no-match; the subscribers and comment filters, sheet and selection; Create, Edit with its aside and action bar, and View; wizard, repeater and relation managers; the action modal, sheet and delete; the palette, toast, error and the collapsed sidebar. Before a page is shot, its tabs, the record's tabs among them, must each hold their label and lie apart.

Full-page viewports must be tall enough to settle the sticky topbar and actions, with separate shots of those parts. Set compact density with support's `compactDensity`, which sets it on the shell's root as the panel does. settle awaits deferred props, scrolls the remaining skeletons into view and returns to the top. Docs previews use the document-sized frame procedure above instead.

Dates are relative to the run day. Hide or mask calendar-, clock- and weekday-dependent content while keeping its geometry:

- `dated()` masks every `<time>`, the monthly audience growth and this month's writer fees. visual.css fixes `<time>`'s width and makes date-input text transparent while keeping its box.
- A `compare_previous` stat hides its figure, `dl:has(> dt + dd + dd) > dd:first-of-type > span:first-child`, and its comparison, `dd + dd`, and keeps each one line tall. Their windows count back from the request's moment across seed days, so hourly changes affect both. The sparkline at the end of the figure's row counts back from the run day, as the daily charts do, and stays visible.
- The posts list's **Published per week** uses Monday-based calendar buckets, which make its bars weekday-dependent. Hide the drawing: masking leaves its edge visible behind a phone's bottom sheet. Daily charts count back from the run day and stay visible.
- Apply visibility:hidden to category-axis text through data-halogen-chart-labels. Hide comment date titles through the internal data-group-row, because no public group hook exists.

Capture overlays without background pages. Use UTC, en-US and reduced motion, and bypass the CSP for visual.css; csp.spec tests the enforced policy.

One baseline set per renderer and browser serves every engine. Inspect the expected, actual and diff images first. Only a verified change in intended appearance warrants `npx playwright test --project=react visual --update-snapshots` from `conformance/browser` with the configured Linux image, which writes both browsers' baselines. Review each changed image, identify the feature that explains it and repeat the run without updates. A refactor must pass unchanged.

### Layout and accessibility

reflow.spec walks every page that the admin reaches, and every page that the Vietnamese editor reaches, at the six widths in both themes, in Chromium and WebKit. On each it rejects overflow past the window, overlapping controls, clipped text that no ellipsis, clamp or scroll explains and form rows whose inputs don't line up, and measures every control against the 24px mouse and 44px coarse targets. Its "the panel's details hold" tests hold the polished details of P72 by their computed styles, at 1440px in both densities and at 390px with touch, in both themes and browsers.

accessibility.spec runs axe on every page kind and overlay in both themes, and covers the non-text contrast that axe lacks, the focus as it follows visits, saves, dialogs and deletes, the 24px mouse and 44px coarse targets and reduced motion.

### Isolation and diagnostics

Scenarios share a deterministic seed and run one after another. Read seeded data, mutate with run-unique names, count observed rows and restore seeded records. Put the domain data a scenario needs in the seed. Begin each scenario with its coverage and mutations comment. Staff's logIn reaches /admin/forge; tenancy scenarios switch to Anvil. Portal scenarios use /login and /write/forge/drafts in Vietnamese, with labels from halogen/vi.json or the portal's catalogs.

Support exports test, expect, logIn, the finders, compactDensity and audit, and the errors, run and renderer fixtures. errors rejects console exceptions and Vite requests except explicit deliberate-failure regexes. WebKit reports the loads that a visit cancels as errors of the page it leaves, so errors sets aside a load error that follows a cancelled load on its page within a second. audit rejects every WCAG 2.2 A and AA violation, whatever its impact, target size included, apart from the rules that a call disables because another check of the suite holds the page to them, as the dashboard's audit leaves target size to the measured targets. Create pages through browser.newContext, because axe opens another page. Scroll lazy charts, managers and View entries into view before waiting. Diagnose kept traces with playwright show-trace, and the expected, actual and diff images in test-results beside the fixture's output.

On CI, download the failing leg's `e2e-traces-<n>` artifact. The number is its zero-based matrix index.

## Finish the authorized lane

Stop only your own processes. Never modify or serve ~/Workspaces/laravel-rust, use port 8000 or write the laravel database. Its --kill-others process group can end the maintainer's app when a child dies. Write only run-owned test databases, and drop them when the run ends.

Match checks to behavior: pure-logic units, compile-fail cases for added bounds, an HTTP case for what every language's panel must answer the same, Forge behavior, denial and invalid-input tests under the right title and panel for what only one language shows, and crate fixtures for contracts and unplaced rules. Owned resources need isolation, ownership and smoke coverage; shared opt-outs need the map's explanation. Async features need fake assertions and a kept origin, and page features need typed helpers. A builder that both languages have gets its parity declaration in each, or a known-missing entry with its phase, and an HTTP case or parity case that starts to pass leaves its known-missing list in the same change.

Run the contract's suites when the wire changes, the relevant conformance, renderer and semantic browser checks, and inspect appearance changes. Documentation needs the structural tests and the affected Shop doctests, and a Go page needs Go Shop's vet, tests and scene test. Previews also need reviewed generation, a clean docs_previews rerun and previews.test.tsx. Commit the contract with its generated types and both backends' copies, and the corpus, snapshots, scenes and applicable baselines, with their sources. Rewrite affected documentation and maps whole, as `AGENTS.md` asks. Build the bundle, the theme, the asset module and the Go module's copies for local tests, and restore them after the browser suite, just before committing.

Full lane verification includes, in `rust/`, cargo fmt --all, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace --no-fail-fast and cargo machete, with `CARGO_PROFILE_DEV_DEBUG=line-tables-only` as CI sets it; in `go/`, gofmt, go vet ./..., golangci-lint, govulncheck and go test ./..., and the vet and tests of Go Shop in `go/examples/shop` and of The Forge in Go in `go/examples/demo`, on SQLite and on PostgreSQL; and at the root npm run build/check/types:check/test, with applicable budgets/browser checks, followed by output restoration. CI then runs the browser suite on every engine in both of its browsers; locally, run the scenarios that cover a change on the engines it touches. A targeted prose-only task needs its documentation checks, without unrelated builds or database work.
