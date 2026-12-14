---
name: testing-halogen
description: Verify Halogen's Rust and Go packages and applications, the shared contract, HTTP cases, builder parity, renderer conformance, Shop samples and previews, Forge feature tests, Precognition, tenant isolation, async fakes and export failures. Use for CI checks, benchmark baselines, generated sources, browser scenarios in Chromium and WebKit on all four engines, accessibility, screenshots and local verification.
---

# Verifying Halogen

Begin with what a user can observe. An answer that both editions owe the user is a shared HTTP case. Behaviour that one language shows is a test of that language, beside the magazine feature that uses it. A [package fixture](#package-fixtures-for-panels-tenancy-and-extensions) is for behaviour that has no place in The Forge, and pure logic is tested in its own package. `AGENTS.md` decides where each test goes. Before testing a change to the sources of an embedded file, [prepare the embedded files](#build-output).

Read the implementation beside `docs/rust/testing/index.md` and the helper inventory in `docs/rust/testing/reference.md`. Load `testing-laravel-rust-apps` for `#[laravel::test]`, factories, `acting_as`, fakes, `app.job`, `app.callback` and `freeze_time`. For Go, read `writing-halogen-go-packages` and the `docs/testing.md` of the resolved `go.laravel.com` module, on `laraveltest.New`, `RefreshDatabase`, `SeedOnce`, `ActingAs` and `webtest`.

## Find the workspace

- Cargo runs in `rust/`. The workspace holds `Cargo.toml`, `Cargo.lock`, the crates `halogen`, `halogen-schema`, `halogen-macros` and `halogen-react`, and two apps: The Forge in `examples/demo` and Shop in `examples/shop`.
- Go commands run in `go/` unless a command names another module. The Go 1.27 module `halogenhq.dev/halogen` holds the panel and the builders, `schema` on `encoding/json/v2`, the `halogentest` kit and its runners, `react` and `lang`. Shop, The Forge and The Forge's Redirects plugin are modules of their own, in `go/examples/shop`, `go/examples/demo` and `go/examples/demo/plugins/redirects`. A `go.work` stays local.
- npm runs at the repository's root. `npm ci` installs the packages, The Forge, Redirects and the browser suite from one lock file, and `--workspace <name>` picks one package.

Both editions read `contract/v1` and the data under `conformance/`: the presence cases in `contract/v1`, the frozen schema corpus in `corpus/v1`, the expression, field-state and wire-name cases in `vectors/`, the builder cases in `parity/`, the HTTP cases in `http/` and Playwright in `browser/`. Tests read these shared files by relative path, and each published package embeds its own copy of the contract, the catalog and the renderer's bundle.

## Select the test layer

| What to verify | Where to look | Targeted checks |
|---|---|---|
| Pure logic | Rust `#[cfg(test)]` modules, including `tests.rs` in directory modules, and adjacent Go `_test.go` files | `cargo test -p <crate> --lib <name>` and `go test ./<package>` |
| Rejected programs | Both crates' `tests/ui/` trybuild fixtures and Go's joined panel boot errors | `cargo test -p halogen -p halogen-macros --test ui` and `go test ./...` |
| Macro errors | Unit tests in `rust/halogen-macros/src/` that expand a declaration and check the error it reports, never the emitted token text | `cargo test -p halogen-macros --lib` |
| Panel fixtures | `rust/halogen/tests/` and its shared `support/` | `cargo test -p halogen --test <file-stem>` |
| Renderer integration | Fixture and embedded renderers, custom page actions, dashboards and the Go root view | `cargo test -p halogen --test renderer --test custom_page_actions --test dashboards`, `cargo test -p halogen-react --test conforms`, `go test . ./react` |
| Contract and round trips | Schema, corpus, scene props and presence cases in all three suites | `npm test --workspace @halogenhq/conformance`, `cargo test -p halogen-schema --test contract`, `go test ./schema` |
| Generated wire types | Core regenerates `contract.gen.ts` and checks for drift | `npm run contract:types --workspace @halogenhq/core` and `npm run check` |
| Builder parity | Declarations against corpus files, plus frozen checksums and query rules | `cargo test -p halogen --test parity`, `go test ./halogentest/parity`, `cargo test -p halogen-schema` |
| Corpus and custom elements | `runCorpus` for every supported version and `runElements` for the element fixtures | `npm test --workspace @halogenhq/react -- corpus` |
| HTTP cases | Forge cases and Shop smoke cases in `conformance/http/` | `cargo test -p halogen-demo --test conformance`, `cargo test -p halogen-shop --test smoke`, `go test ./tests/conformance` in Go Forge and `go test ./tests/smoke` in Go Shop |
| Documentation structure | `rust/examples/shop/tests/docs_pages.rs` checks the three sets of pages, their navigation, front matter, includes and regions, frozen samples, links and anchors | `cargo test -p halogen-shop --test docs_pages` |
| Samples | Shop's `src/docs/` compiles with its library, `tests/docs/` runs the test samples on the seeded shop and `tests/compile_fail/` holds the rejected ones, beside Go Shop's `docs/` packages | `cargo test -p halogen-shop --test docs --test compile_fail`, and `go vet ./...` followed by `go test ./docs/...` in Go Shop |
| Preview scenes | Shop's scene mapping, committed JSON, the React frame and Go's comparison with the same scene IDs | `cargo test -p halogen-shop --test docs_previews`, `npm test --workspace @halogenhq/react -- previews`, `go test ./tests/scenes` in Go Shop |
| Domain behavior | Each Forge's `tests/<area>` with an explicit `DATABASE_URL` for the engine under test | `cargo test -p halogen-demo` or add `--test posts`, and `go test ./...` or `go test ./tests/posts` in Go Forge |
| Frontend | Vitest in Node for core and jsdom for the renderer, plus each workspace's TypeScript checks and page-map proofs | `npm test` and `npm run types:check` |
| Static checks | Framework boundaries, unused dependencies, generated props, formatting, lint and Go analysis | `npm run check`, `cargo machete`, `go vet ./...`, `go tool -modfile=tools/go.mod golangci-lint run ./...` and `go tool -modfile=tools/go.mod govulncheck ./...` |
| Browser and database behavior | Both Forges on PostgreSQL, MySQL, MariaDB and SQLite, with Chromium and WebKit coverage as described under [Browser scenarios](#browser-scenarios) | `npx playwright test` in `conformance/browser` |

`npm run check` reads the bundle in `packages/react/dist/panel`, so build first. The root check runs the neutrality gate, Knip and `props:check`, which regenerates the `.schema.d.ts` files of the demo, Redirects and Shop with json2ts and fails on a difference, and then each workspace's check. Those cover formatting, lint, strings, the absence of agent attributes and replaced libraries, registry files, values and browser selectors, with neither Cargo nor Go. The root `types:check`, `test` and `build` run each workspace's script of the same name.

`cargo install cargo-machete --locked` installs cargo-machete, whose version CI pins. `rust/Cargo.toml`'s `[workspace.metadata.cargo-machete.renamed]` table tells it that `laravel` is the library of `laravel-rust`. Go keeps its tools in `go/tools/go.mod` and `go/tools/go.sum`, and `go get -tool -modfile=tools/go.mod <module>@<version>` updates one.

### Review generated output

Role snapshots live in `rust/examples/demo/tests/snapshots/<slug>.<role>.json`, and in `testdata/snapshots/` beside the Go test. A test whose snapshot or Rust Shop preview scene is missing or stale writes the result and fails: review the diff, rerun until it passes untouched and commit the generated files with the change. Go Shop reads the same scenes. The parity and HTTP runners never write expectations, which come from the contract and Halogen's rules.

A wire change edits `contract/v1` and the Rust and Go types, then runs these commands at the repository's root before testing. Both copies of the contract and the generated `packages/core/src/contract.gen.ts` are committed with it, and the frontend job compares both copies with the original.

```shell
npm run contract:types --workspace @halogenhq/core
for copy in rust/halogen-schema/contract/v1 go/schema/contract/v1; do
    rm -rf "$copy" && cp -R contract/v1 "$copy"
done
```

A released corpus checksum never changes. v1 grows by a file of its own, whose checksum is appended to `conformance/corpus/v1.sha256` and which gets its [parity case](#builder-parity), as chart widgets, upload handling, filter forms and layouts, list items and modes, saved views, table pagination and queries, and resource names did.

Review trybuild's diagnostics on the toolchain of the minimum Rust leg in `.github/workflows/tests.yml`, with the committed `rust/Cargo.lock`, and use `TRYBUILD=overwrite` there alone. Keep the compiler's and the framework's wording, even when a move changes only a source path. The other legs set `HALOGEN_SKIP_COMPILE_FAIL=1`.

### Build output

Tests use the bundle and catalog built from the sources under test.

| Source | Rust copy | Go copy |
|---|---|---|
| `packages/react/dist/panel` | `rust/halogen-react/dist` | `go/react/dist` |
| `packages/core/lang/en.json` | `rust/halogen/resources/lang/en.json` | `go/lang/en.json` |

The fifth output is `rust/examples/demo/public/build`: `halogen/theme.css` from `build:theme`, and the asset module `halogen-extensions.js` with its `halogen/*.js` chunks from `build:halogen`. CI alone commits these five outputs, so agent branches and pull requests never carry them.

#### Local tests

After `npm ci`, build core, the renderer and the demo's frontend at the repository's root, into empty output directories: Vite keeps the theme through the asset build, and it would keep obsolete chunks as well.

```shell
npm run build
rm -rf rust/halogen-react/dist go/react/dist
cp -R packages/react/dist/panel rust/halogen-react/dist
cp -R packages/react/dist/panel go/react/dist
cp packages/core/lang/en.json rust/halogen/resources/lang/en.json
cp packages/core/lang/en.json go/lang/en.json
rm -rf rust/examples/demo/public/build
npm --prefix rust/examples/demo run build:theme
npm --prefix rust/examples/demo run build:halogen
npm run check
```

A Go change whose frontend sources are unchanged can use the committed Rust copies. Clear the destination first, so that the files land in `dist` itself.

```shell
rm -rf go/react/dist
cp -R rust/halogen-react/dist go/react/dist
cp rust/halogen/resources/lang/en.json go/lang/en.json
```

The Rust binary embeds the bundle when it builds, and `APP_DEBUG=true` makes it read the bundle from disk instead. `npm run watch --workspace @halogenhq/react` writes into `rust/halogen-react/dist`. Keep the outputs through the feature and browser tests, then restore the copies and clean up added chunks right before committing, as `.claude/workflows/halogen-phase.js` does.

```shell
git restore --source=HEAD --staged --worktree -- rust/halogen-react/dist rust/halogen/resources/lang/en.json rust/examples/demo/public/build go/react/dist go/lang/en.json
git clean -fdq -- rust/halogen-react/dist rust/examples/demo/public/build go/react/dist go/lang/en.json
```

#### What CI tests

Every required check of `tests`, `assets` and `bench` runs on the pull request's latest commit (D8). Job names tell workflows and matrix legs apart, such as `bench frontend`, `demo on MySQL 8.4` and `e2e on SQLite`. A path filter can leave a required check pending.

The `frontend` jobs of `.github/workflows/tests.yml` and `.github/workflows/bench.yml` run `npm ci` and `npm run build`, copy the bundle and the catalog into both backends, clear the demo's build directory and build its theme and asset module. The jobs after them replace the committed outputs with that commit's artifacts.

| Artifact | Contents | Consumers |
|---|---|---|
| `frontend-build` | Rust bundle and catalog plus the demo build | `rust`, `databases`, `plugin-template`, `skeleton`, `e2e`, `mcp-authorization-server` and `bench` |
| `go-copies` | Go bundle and catalog | `go`, `go-databases`, `go-plugin-template`, the Go legs of `e2e` and `go-bench` |

The tests workflow compares each copy with its source, both copies of the contract included. It sets `CARGO_PROFILE_DEV_DEBUG=line-tables-only`, which keeps locations in backtraces while it lowers the linker's memory and disk use.

- `rust` tests laravel-rust's minimum, its latest release and its `0.x` branch. `databases` runs The Forge's feature tests on PostgreSQL 15 and 19, MySQL 8.4 and 9.7, MariaDB 10.11 and 12.3, and SQLite. With `--no-fail-fast`, the other binaries finish after one fails, so read the final list of failed targets.
- `go` needs no Node. For Laravel for Go's minimum in `go/go.mod`, its latest tag and its `0.x` branch, it selects one version of the dependency across the modules. It runs vet, golangci-lint, govulncheck and the tests on Halogen, then vet and the tests on Shop, The Forge and Redirects, with SQLite and with separate PostgreSQL 18 databases. `go-databases` covers the other PostgreSQL releases and the MySQL and MariaDB matrix above on each framework leg.
- `plugin-template` and `go-plugin-template` generate a plugin with a migration and an element from each Shop's console and test it outside the host on SQLite. The Rust crate is checked with Shop's `rustfmt.toml`, whose settings the generator formats it with, and its package contents are checked too. The Go module is checked with gofmt and vet.
- `e2e` runs both Forges on PostgreSQL 18, MySQL 8.4, MariaDB 11.8 and SQLite. The arm64 runners install Chromium's headless shell, and the matching Linux image supplies both browsers for the screenshots and WebKit for the layout checks. Every engine shares one set of baselines. A failed leg uploads `e2e-traces-<n>`, where `<n>` is its zero-based matrix index.
- `assets` runs `npm audit`, builds before `npm run check`, then runs `npm run types:check`, `npm test` and size-limit. The copy comparisons belong to `tests`.

The benchmark workflow runs on every pull request, every push to `main` and on manual dispatch. The Rust benchmark covers the four engines of the browser matrix at 10,000 and 1,000,000 rows and uploads `bench-<engine>` JSON. The Go benchmark covers PostgreSQL 18 and SQLite.

On a pull request, `.github/scripts/bench-baseline.sh` searches the last 50 completed runs on `main` for the latest complete report of a push or dispatch whose job for that engine passed. It checks the engine, the bundle, the row counts, the cases and the failures before it sets `BENCH_BASELINE`. Without a baseline the leg fails, unless `bench-without-baseline` allows an engine's first report. The `accept-bench-regression` label allows an intended regression, and the next qualifying report on `main` becomes the baseline.

#### What CI commits

On a push to `main`, `.github/workflows/build.yml` watches `contract/**`, `packages/core/**`, `packages/react/**`, `package.json`, `package-lock.json`, `.node-version`, `rust/Cargo.toml`, `rust/Cargo.lock`, the four Rust crates, `rust/examples/demo/**` and the workflow itself. The Rust inputs count even when the frontend is unchanged.

The `halogen-bot` GitHub App checks out the latest `main`. The job builds and checks the bundle, the catalog and the contract's copies, and builds the theme and the asset module into an empty `public/build`. When the five outputs change, `halogen-bot[bot]` commits and pushes them with the app's token and `[skip ci]`, so that no other run starts.

A successful build on `main` deploys [demo.halogenhq.dev](https://demo.halogenhq.dev) through `.github/workflows/demo.yml`, whether or not it committed outputs; any other result skips the deploy. Both workflows also run by hand on `main`. The [documentation site](https://halogenhq.dev) deploys by hand, outside this repository.

### Design tokens

`packages/core/src/tokens.test.ts` runs in Node over both themes, both densities and coarse pointers (D45). Text needs a contrast of 4.5:1. Control boundaries, rings, strong borders, selected fills and chart marks need 3:1 after their opacity is blended, and decorative borders have no minimum. Compact sizes shrink together, while mouse targets reach 24px and coarse targets 44px.

The tests cover the page padding of 16, 24 and 32px, a column minimum of 14rem, a 320px aside, 1280px of content, the top bar's offsets and the order of layers too. When an assertion fails, fix the token.

## The contract

`contract/README.md` sets the rules. All three suites run offline over the same corpus, scene props and presence cases.

- `packages/conformance/src/contract.test.ts` compiles every v1 file in strict mode with Ajv 8's `ajv/dist/2020` and `ajv-formats`.
- `rust/halogen-schema/tests/contract.rs` registers the embedded `halogen_schema::contract` files with `jsonschema`, validates each document and round-trips it through its Rust type. Each scene prop needs its page prop and passes through that page's props type. A failure names the JSON pointers that were dropped, added or changed.
- `go/schema/contract_test.go` validates with `halogentest.Validate` and round-trips with `encoding/json/v2`. The kit registers `schema.Contract()` under `schema.ContractBase` with santhosh-tekuri/jsonschema and no external loader. `halogentest.CorpusParts` pairs each part with its definition: it takes the paginator without the list's records and merges the query settings over an unfiltered first page with no search or group.

`loadContract`, in `go/halogentest/contract.go`, runs once per test binary through `sync.OnceValues` and compiles each definition on first use, which the first test's timing includes.

A presence file gives a `ref`, a valid `document` and `cases` for `absent`, `null` and `value`. The cases cover page and shared props and nested definitions such as `Panel` and `OptionForm`. Rust reads such a field as `Option<Option<T>>` with `serde_with`'s `double_option`, and Go as `schema.Nullable[T]` with `omitzero`, so an omitted field stays absent and an explicit null survives serialization.

When a field gains a state, add its cases and any definition file it lacks, change both types, and register the definition in Rust's `presence_round_trip` and Go's `presenceReader`: the suite fails on a definition it doesn't know. Go reads typed built-ins as the tagged `BuiltinComponent` and `BuiltinColumn`, while the open `Component` and `Column` of forms, infolists and tables keep any JSON props.

## Builder parity

`conformance/parity/cases.json` maps each frozen file to a declaration that each language builds. The runner compares the built JSON with the file and reports the first JSON pointer that differs. A difference on purpose goes in the case's `rust` or `go` field, as a `replace` map of JSON pointers with a `note` that says why.

- In `rust/halogen/tests/parity/`, `main.rs` runs the cases and `every_case_is_built_or_known_missing` checks the coverage. `declarations.rs` maps each ID to a function over the real builders and fixture models.
- In `go/halogentest/parity/`, a `func(t testing.TB) []any` is registered by ID in `halogentest.Declarations`. `halogentest.ReadParity(t, "../../../conformance")` reads the shared data, `AssertCoverage` checks the mapping, and `AssertBuilds` compares each part and validates it against the contract.

Each case has, for each language, either one implementation or an entry in `conformance/parity/known-missing.json` with its `language`, `declaration` and `phase`, which leaves when the declaration lands. A declaration without a case fails, and so does a corpus file without a mapping. When a builder disagrees with a released case, investigate the builder and keep the frozen file.

## HTTP cases

Write the expected values first. The format, `conformance/http/case.schema.json`, adapts Filament's cases, one `<area>/<case>.json` under `conformance/http/`. The two Forges run every case outside `smoke/`: accounts, actions, the activity log, the API, authentication, discussions, editable columns, exports, global search, imports, lists, nested resources, notifications, pages, Precognition, protected state, realtime, relation managers, resources, security, tenancy, uploads, visits, widgets and writes. Both Shops run `smoke/`.

A case has a `description`, an optional `persona` from the seed's `Role`, which a guest's case leaves out, and ordered `steps`, each a `request` with its expected `response`.

- A request sends `method` and `path`, and as it needs them `query`, `headers`, `from`, a `persona` for the step, `json` or `form`, and uploads in `files`. For Inertia it takes `inertia`, `version`, `partial` with `component` and `only` or `except`, and `followRedirects`.
- A response expects `status`, then the headers, redirect path or URL, JSON body, component, props, flash and errors that matter. A null header means absent, `"$any"` matches any present value, `"$etc": true` allows more keys in an object, and every other value matches exactly. A difference on purpose is a `rust` or `go` replacement of pointers in the response, with its required note.

The runners keep cookies per persona and send the last page's asset version unless the step sets one. An Inertia GET, or an Inertia request that follows redirects, comes after a full page, since without a version the runner refuses the visit instead of earning a 409. Every page passes the contract checks for full or partial props, flash and errors, and a failure names the case, the step and the differences.

Rust's `halogen::testing::HttpCases::read(directory)` validates the format when `contract-checks` is on. Pick a case with `case(name)` and run `assert_passes(&app, act_as)`, whose callback signs each request in as the chosen role. `rust/examples/demo/tests/conformance.rs` uses `seed_once(app::seeders::database)`, a fixed `APP_KEY` for the seed's encrypted data and the first seeded member of each role, and `every_case_runs` catches a case without a test. Rust Shop's runner is `rust/examples/shop/tests/smoke.rs`.

Go's `halogentest.ReadHTTPCases(t, directory)` validates the format. `Names()` lists the cases and `Case(t, name).Run(t, client, actAs)` runs one over a `*laraveltest.Client`, with a `NewBrowser()` per persona on `APP_URL`'s origin. `halogentest.ActAsFirst[models.User](t, ctx, "role")` picks the first seeded member. The runner reads the `data-page` script of a full visit and the JSON of an Inertia visit.

In `go/examples/demo/tests/conformance`, `RunEach(t, names, missing, open)` gets a seeded `tests.New` client and `ActAs` for each subtest, with Rust's fixed key. `ReadKnownMissing` reads the `known-missing.json` beside the runner. A listed case that fails skips with its phase, while a listed case that passes and an unknown case name fail the run, so a passing entry leaves in the same change. Go Shop's `go/examples/shop/tests/smoke` runs each smoke case with `RefreshDatabase` and `SeedOnce`.

## Renderer contracts and conformance

A renderer's crate runs `halogen::testing::assert_renderer_conforms::<R>()`, and `rust/halogen-react/tests/conforms.rs` runs it over the real React bundle. It checks these together:

- The ID is a plain name and the schema is `schema::VERSION`.
- The bundle holds `app.js`, `app.css`, `fonts.css` and a Vite manifest that parses. Every shared entry, Halogen's and the renderer's, is both a manifest entry and a file.
- Each page of `PageComponent::ALL` is a file under the manifest key that `Renderer::PAGES` and `EXTENSION` give. A moved page can lose its key, such as `src/pages/Resources/Index.tsx`, which breaks the root view's preloads.
- Each required stub exists, and the stylesheet is a file of the renderer's npm package.

Neutral panel tests use the static renderer in `rust/halogen/tests/support/renderer/`, whose empty modules, shared entries, manifest, stylesheet and stubs follow the contract. Go's `halogentest.NewFixtureRenderer()` serves its equivalent under `/vendor/halogen-fixture/`, registered as a renderer package as `go/views_test.go` and `go/locale_test.go` do. Both fixtures serve tests alone.

`go/react/react_test.go` runs `halogentest.AssertRendererConforms(t, react.New())`, compares the stubs with Rust's and serves the embedded bundle under `/vendor/halogen-react/` without Node. It checks compression, immutable hashed chunks without `?id=`, the package's stylesheet, the preloads of the entry and the first page, and the manifest entries of the import map's Halogen and renderer modules.

`runCorpus` and `runElements` of `@halogenhq/conformance` bind to the renderer's mount functions. `packages/react/src/corpus.test.tsx` draws forms, infolists, lists, relation tables, widgets, render hooks and custom page actions through `scenePage` and `SceneView`, and Testing Library drives the DOM events. A console error or a WCAG 2.2 A or AA violation from axe fails the suites.

Query by role, label and text. `data-halogen` hooks and assertions on whole text are for a hook's own contract, such as chart labels. The corpus limits the kinds of queries, covers each supported schema version and N-1 behaviour and checks Lucide against `LUCIDE_VERSION`. The element suite covers naming, properties, change, blur, live state, column and entry values, widget and hook props, page layout and header actions. The shell's, tenant's and navigation's props are covered in the renderer or the browser.

In jsdom, `ResizeObserver` is off for the corpus's chart scenes alone, so that charts take their initial size, since table widgets need it to observe their scroll edges. In cold and warm runs, wait for suspended client tables, lazy controls, layouts, actions, entries and table parts before querying synchronously.

Behaviour of one renderer stays in its Vitest tests. The neutral crates, Go outside `go/react` and `go/examples`, core and the conformance package never use the words `react`, `tsx`, `jsx`, `vue` or `svelte`, or a framework's adapter, not even in fixture names, messages or manifests, and the root neutrality checks stay as they are.

## Shop samples and docs previews

Load `writing-halogen-docs` and its Shop reference for the pages' structure, the domain data and the samples' conventions. A Rust sample is a region of a Shop file between `//#region <id>` and `//#endregion <id>`, which its page includes with `::include[<file>#<id>]`: a variant of the reader's app in `src/docs/<section>/<page>.rs`, a test or a discovered declaration in `tests/docs/<section>/<page>.rs`, or a rejected program in `tests/compile_fail/`. Shop's library builds no tests, so a test sample is a file of `tests/`. `src/lib.rs` includes `README.md` and `rust/halogen/README.md`, whose fences `cargo test -p halogen-shop --doc` runs. The Forge supplies the domain tests, and Shared pages have no Rust or Go samples and no previews.

`rust/examples/shop/tests/docs_pages.rs` reads the pages with pulldown-cmark and their front matter with serde-saphyr, without a database. It checks front matter, navigation, the outline, links and anchors, rejected words, the frozen samples and both Shops' includes and regions. No page holds a `rust` or `go` fence. Each Rust page has a Go counterpart with the same ordered H2 and H3 anchors, a permitted Rust-only mark or a phased entry in `docs/go/known-missing.json`. Its page includes every Rust region, and no region under `src/` holds a test. Every Go region takes the ID of a Rust region that its page includes.

An include's `meta` takes `title` and `preview`, once each. A `preview` holds nonempty alt text, names a region of a library sample under `src/` and needs a committed scene, and a rejected sample has none. Keep double quotes and backslashes out of the values.

### Go Shop's samples and scenes

Go Shop's samples are packages under `go/examples/shop/docs/<section>/<page>/`, such as `admin` and `tests`. Each region is marked with `//#region <id>` and `//#endregion <id>`, under the ID of the Rust region it translates. `go vet ./...` and `go test ./...` in Go Shop compile the samples, run their tests and run the smoke cases.

`tests/scenes/scenes_test.go` compares Go's declarations with the shared JSON in `rust/examples/shop/previews/`.

| Map | Comparison |
|---|---|
| `scenes` | `TestEachPreviewedSampleDrawsItsRustScene` compares the form, table, infolist or record actions on the sample resource. |
| `pageScenes` | `TestEachPreviewedPageDrawsItsRustScene` boots the resource with the renderer and seed, visits the mapped URL as admin and compares resource and header actions. |
| `inputScenes` | `TestEachPreviewedInputSampleDrawsItsRustFields` compares input fields. |
| `widgetScenes` | `TestEachPreviewedWidgetDrawsItsRustScene` compares widget content. |
| `toastScenes` | `TestEachPreviewedNotificationDrawsItsRustToast` compares the notification toast. |

`TestEachRegionWithARustSceneHasOne` catches a region that has a Rust scene and no mapping. A difference Go can't draw yet is recorded with its phase, and the sample keeps its intent.

### Scene generation

`rust/examples/shop/tests/docs_previews.rs` maps each previewed region, in `scenes()`, to the builder that the region shows, and `previewed()` reads the regions that the Rust pages include with a `preview`. The two sets are equal, so a new preview needs its entry, such as `form_scene(forms::text_input::usage::form(Form::new()))` for `forms/text-input/1`.

| Section | Scene and record selection |
|---|---|
| Forms and layouts | `form_scene` over the sample's form. Edit shows the first record after `format_states`. An input with no records starts on an empty Create form. |
| Tables | `list_scene` over a resource. Show all sample records unless illustrating an empty state. |
| Infolists | `infolist_scene` over a resource. Show the first record with repeatable View states. |
| Actions | `action_scene` opens the first action's modal or confirmation through the runner. Use the last sample record, an open order for order actions, or the list header for resource actions. |
| Widgets | `widget_scene` over database-free stats, stat arrays, a stats overview or chart content, including supported `Result` wrappers. |
| Resources | `resource_page_scene` with the resource's header builders and an explicit View, Edit, Create or Index. View uses the first record and Edit the last. |
| Notifications | `notification_scene` serializes the toast that a builder makes, without delivering it. |

`preview!` wraps a free table or infolist builder in a resource with the model's Shop policy, so that relation names resolve. A relationship column or entry binds only inside a resource's `table` or `infolist`, so a sample with one is a method of a resource.

`Sample` supplies records from the seed, loaded options and relationship labels by path, nested values such as `items.product_id` and `page.product.product_id` included. Repeatable entries wrap their items as `{ "values": …, "urls": {} }`. For a list, `list_state` applies the sort levels, grouping, filters and the tab badges asked for, and `chosen_query` shows a sort or grouping the user picked. Break ties by a stable key, and give date groups, query filters and tab predicates explicitly: the frame makes no database query or server visit, so the groups and counts must be in its props.

`cargo test -p halogen-shop --test docs_previews` compares semantic JSON, writes changed or missing scenes, removes obsolete ones and fails on drift. Its `missing` check walks named fields, columns and entries through layouts against the top-level keys of Edit, View or the first row of a list. Nested containers and later rows are yours to inspect. Create forms, empty lists, action inputs, widgets and toasts skip the value check.

Fill missing values in `Sample`, review the generated and deleted scenes, rerun until it passes untouched, and commit the scenes with their pages. A serialized scene can't show a callback or an interaction: closures over the record such as `computed`, `default_with` and `icon_with` don't run, an Edit record hides Create's defaults, and an expression needs the fields it reads. Leave the marker off an option that can't show at rest, or rewrite the page around a sample where it can.

### Renderer checks and screenshots

`npm test --workspace @halogenhq/react -- previews` runs `packages/react/src/previews.test.tsx`, which loads the committed JSON eagerly, requires every scene and mounts each with `scenePage` and `SceneView` from `packages/react/preview/scene.tsx`. It waits for lazy content and for body text, which a lone icon doesn't supply, and fails on an unknown component or a console error. Widget previews turn `ResizeObserver` off so that charts take an initial size in jsdom.

The tests and the frame share `preview/client.ts`, which answers select options from the scene's data and an `actionModal` partial reload from a record action's footer. Check the buttons and fields of the open dialog, the restock action's among them. A request it doesn't support fails offline.

The toast tests stub `scrollHeight`, `offsetHeight` and a `ResizeObserver` that reports on observation and on demand, and the scene sizes itself to its content as it enters and after changes such as a font loading or a narrower width. The tests of `atRest` in `preview/rest.ts` stub animation frames, fonts, `getAnimations` and loading counts, and wait through successive loads, fonts and finite animations while ignoring endless spinners. A mock of `@/lib/toast` delays `toast()` the way the icon's and the actions' code does. `src/components/suspense.test.tsx` checks that loading lasts from the fallback to the content.

`npm run build:preview --workspace @halogenhq/react -- --outDir <folder>` builds the frame, and `npx vite preview --config vite.preview.config.ts --outDir <folder>`, run in `packages/react`, serves it on a free port. Inspect `?scene=<section>/<page>/<n>` in both appearances at 286px below `md`, 433px up to `xl` and 661px from `xl`. The widest column is 898px.

Listen for `{ halogenPreview: { ready: true } }` with a window `message` listener; a standalone frame is its own parent. Its first render commits and paints with no pending content, fonts or finite animations, counting Suspense fallbacks, placeholder icons, the toast's delayed code and its entry. Size the viewport to the document height it reports, and measure again after a width change, since a tall viewport moves fixed dialogs and toasts. Action and notification scenes reserve the height of the overlay or stack and clear the shell's minimum height.

A height that changes after readiness without input breaks the space the site reserves. Delay chunks such as `notification-actions-*.js` and fonts such as `*.woff2` with Playwright's `page.route`, record the messages and check that the scene is drawn at readiness and keeps its height.

Compare the alt text with the labels, values, icons, colours, disabled states, density and nesting on screen. A toast preview stays at the bottom end and can't show its expiry. An option that needs a 48rem or 56rem container or the `md` viewport doesn't fit the three posters, so it stays unmarked. The docs skill covers writing the page, and the frontend skill the frame's behaviour.

## Package fixtures for panels, tenancy and extensions

The crate's integration tests share `rust/halogen/tests/support/`, imported with `pub mod support;`. The test crate supplies its panel and any stores or trait implementations of its own. Halogen leaves the driver to the host, and its dev-dependencies turn on PostgreSQL for the tests.

- `support/mod.rs` defines one `User` with `id`, `name`, `is_editor`, `reads_metrics`, `reads_reports` and `works_for_anvil`. `EDITOR` is Ann, with both read flags, and `WRITER` is Bao, with every flag clear. The user implements `Authenticatable`, and the `Users` session provider finds nobody, so a signed-in request goes through `acting_as`.
- `support::create(panel)` builds the application, and `support::configure(panel)` lets a test add services, another panel or other configuration before `.create()`. It follows `plugin_app`'s setup with a local user, so a test can implement the notification and impersonation traits. `Write` names the second panel, and `boot_report` returns the panic text of an expected boot failure.
- `support/tenants.rs` defines `Publication`, `FORGE` and `ANVIL`. Publications resolve by slug and implement `RouteModel`, `RouteParam`, `HasKey` and `Tenant`. The user's `HasTenants<Publication>` always includes The Forge, `works_for_anvil` adds The Anvil, and `PUBLISHER` is the editor with both memberships.
- `support/renderer/mod.rs` defines `renderer::Fixture` over a static bundle. `support/elements/`, `support/openapi/` and `support/themes/` hold the inputs of their tests.

| File in `rust/halogen/tests/` | What it covers |
|---|---|
| `activity_log_tenants.rs` | Two panels share an image library. Each keeps its own log, URLs, record actions and bulk actions. The archive opts out of logging and has no timeline. The tests run a shared action in both panels, check denials and expect 404 for unregistered actions. |
| `api_panels.rs` | API or MCP without a UI, missing browser routes and assets, rejected panel configurations, authentication challenges, protected resource metadata, OpenAPI 3.1 output and page actions with input and scope checks. |
| `authorize_with.rs` | `Panel::authorize_with` can deny access before a policy or custom page authorizes it, or defer to that decision. The panel lists the page ability. |
| `billing.rs` | Subscribed Forge and unsubscribed Anvil, billing redirects and toasts, blocked writes, JSON 402, exempt pages and resources, provider and route checks. |
| `clusters.rs` | A dashboard and custom page under a cluster, paths, breadcrumbs, actions, access-filtered sub-navigation, deferred badges and rejected home or navigation placements. |
| `custom_page_actions.rs` | Typed header actions on custom pages, visibility, disabled and denied states, unknown actions, modal input and a wizard step's Precognition callback. |
| `dashboards.rs` | `home_url` for the panel root and logo, and invalid combinations of dashboard slug, title, home and widget placement. |
| `discussions_in_panels.rs` | A page thread per publication and notification delivery under the originating panel's tenant and access rule. |
| `guest_access.rs` | Guest opt-in, store restrictions, redirects and JSON denials, navigation for guests and signed-in users, and the login page's sign-up link. |
| `plugin_providers.rs` | Setting up and disabling a supplied second factor from the profile and grouping a provider's global search results. |
| `plugin_settings.rs` | Navigation groups, second factors, CSP sources and widgets added alongside host settings, widget exclusions and boot reports for conflicts. |
| `renderer.rs` | Fixture bundle delivery, root links, preloads, import maps, debug-page CSP and boot failures for a missing renderer, incompatible schema or incomplete bundle. |
| `resources_with.rs` | `Panel::resources_with` adds a column and header, record, record page and bulk actions. Tests check name collisions, policy abilities and transactional execution. |
| `schema_pages.rs` | Slugs, navigation and access for a shared page, panel-specific header action visibility and execution, headings, widgets, paginated `TableSource` queries and limits, live state and derived input schema. |
| `store_resources.rs` | In-memory stores, policies, lists, pages, writes, version conflicts and opt-out, collection runs, events, saved files after listener failure, store capabilities and impersonation boot checks. |
| `tenant_domain.rs` | Tenant hosts, invalid domains, missing or inaccessible titles, default redirects, full Inertia navigation across hosts, login on the panel host and a route prefix confined to one panel. |
| `tenant_isolation.rs` | `assert_tenant_isolation` passes for a scoped pitch store. A `should_panic` test checks that it identifies a leaked Anvil pitch when the store ignores the tenant. |
| `themes.rs` | Preset asset URLs and delivery, stylesheet and color order, density overrides, duplicate IDs and unavailable assets. |

A request picks its tenant with `app.halogen().tenant(&FORGE)` or an explicit URL, and the second panel with `panel::<Write>()` before the tenant. An Inertia visit sends `X-Inertia` and the asset version from `page().version`, or it earns a 409. A write that returns a page uses `submitted_from`, and one that returns JSON accepts `application/json`. Carry cookies through the redirects to a Halogen page before checking a flashed toast with `assert_notified`.

`StoredRecords` reads the records under every scope. Halogen implements `HasKey` for Laravel's models and `StoredRecords` for serializable models, over the model's table on its connection. Fixture rows may supply `HasKey` and implement `StoredRecords` when a test needs unscoped reads, as the pitch store does.

An extension's crate tests without a host. `assert_plugin_conforms::<U, P, R>()` checks a plugin, or `assert_plugin_conforms_in::<P, R, _, _>(panel)` in a panel of its own. Feature tests build on `plugin_app(base_path, panel)`, `FixtureUser` and `sqlite::memory:`, and a theme uses `assert_theme_conforms::<T, R>()`.

## Domain tests in The Forge

Pick the magazine's record and the area that owns the behaviour. Each Forge's README keeps its persona, login, layout, coverage and first-use inventories in line with the tests, and `halogen-components` says where a feature belongs. A resource local to a test is only for misuse, a hostile configuration, a race or a security opt-out. Pure `TableSource` logic stays in `rust/halogen/src/table/source.rs`.

Rust has a test crate per area in `rust/examples/demo/tests/`, each with its `main.rs`, topic files and shared support, and Go has packages under `go/examples/demo/tests/` over `tests.New`. Both cover activity, audience, comments, events, media, pages, panel, portal, posts, smoke, staff, taxonomy and tenancy, and Go adds actions, console, domains, fields, plugins, security and stores. Each Forge has a conformance runner.

| Rust tests under `rust/examples/demo/tests/` | Start here for |
|---|---|
| `panel/boot_check.rs` and `panel/doctor.rs` | Portal boot, panel ID ordering, duplicate or nested panel actions, social login configuration, nullable cursors and required indexes |
| `portal/sign_up.rs` and `portal/submit_for_review.rs` | Registration events, password mismatch, verification and the same action placed on different resources in the two panels |
| `portal/` and `tenancy/membership.rs` | Magazine login, drafts, waiting and registration, switching titles, guest redirects before lookup and inaccessible titles |
| `tenancy/isolation.rs` and `tenancy/ownership.rs` | Foreign records, forged ownership and related keys across title-owned resources |
| `activity/page.rs` and `posts/discussions.rs` | The title recorded for a write and membership at mention and notification delivery |
| `posts/uploads.rs`, `events/slides.rs`, `events/speakers.rs` and `audience/issues.rs` | Covers, content images, meetup slides, nested headshots and sponsor logos |
| `posts/table.rs` and `comments/queue.rs` | Weekly groups, multi-sort, tabs, reading time and query filters, moderator-zone day groups and cursor scroll |
| `audience/subscribers.rs` and `taxonomy/categories.rs` | Lazy tables, column search, builder segments, paging, exclusions and queued unsubscribe, plus client sorting and search |
| `posts/saved_views.rs` and `comments/saved_views.rs` | Private, shared and default views scoped by title |
| `export.rs` and `import.rs` under `posts/` and `audience/` | Files, rows and background workflows |
| `pages/dashboard.rs` and `pages/calendar.rs` | Dashboards and shared Calendar handlers |

`assert_resource_smoke` runs for the roles a resource allows, and the other roles' denials are asserted; Go's is `halogentest.AssertResourceSmoke` in `tests/smoke`. A new resource or helper joins the smoke coverage and the README's maps. `install.rs` runs the installer and the generators over fixtures, generating a renderer, a theme and a panel among them. Redirects checks its custom element's notice with `assert_plugin_conforms` across renderers.

Each Rust area includes `#[path = "../support/mod.rs"] mod support;`, which supplies `forge`, `anvil`, verified staff, the `Masthead` matrix of roles, `ActingAsStaff` on requests, form actions and state, challenge helpers, `draft`, `pending_comment`, `new_post`, query listeners and a failing notification store.

### Context and deterministic records

Staff reach `/admin/forge` through `tenant(&forge)`, while login, MFA, confirmation and the end of an impersonation stay under `/admin`. Admins reach every title, and other users need a membership. An owned record gets its publication explicitly, or recycles it across nested factories, or a factory may create another title and leave the expected list empty. Scope Go's slug lookups to a title as well: both titles may share a section's or a tag's slug, and PostgreSQL promises no row order.

Outside a request, `app.halogen::<User>().tenant(&forge).scope(async || …)` gives the context for direct resource methods, the URLs of resources, pages and actions, and `QueuedImport::store`. `export_rows`, `export_rows_with` and `import_row` enter the test panel's context themselves. `Workplace` restores the panel, the tenant and the write origin for jobs, callbacks and workflow steps, so `app.job`, `app.callback`, `run_import_workflow` and `deliver_discussion_notification` need no other scope, and the host's jobs inherit the hidden context.

The admin's smoke tests recycle records under the default tenant and panic without one. `assert_tenant_isolation` tests isolation against a foreign row, and `assert_tenant_owns` tests creates with a forged owner or foreign related IDs. Reach the rows that a default hides by clearing the filters and checking the tabs. The coverage map explains each shared resource, such as staff, meetups, venues, agenda items and redirects. Saved views and widget caches stay per tenant. Portal tests use `panel::<Write>().tenant(&forge)`, Vietnamese and `acting_as` without MFA. Shared actions run in both panels and refuse a run outside their registration.

Set `DATABASE_URL` explicitly. Rust defaults to PostgreSQL; MySQL and MariaDB take `--no-default-features --features mysql` with `mysql://` or `mariadb://`, and SQLite takes `--no-default-features --features sqlite` with a private file URL ending in `?mode=rwc`. With laravel-rust 0.3.0 (U31), `refresh_database` leaves the named database alone, and the server's user needs permission to create the test databases. Parallel SQLite tests use numbered copies beside the file. Go's `RefreshDatabase` uses numbered copies on a server and gives each client its own database for `sqlite::memory:`.

The posts' full-text tests skip MySQL and MariaDB, since InnoDB indexes committed rows and the tests run in transactions (U49). Check NULL-last ordering, accent and case folding on those engines, SQLite's ASCII case folding (D41), date buckets, grouping, cursors and saved views. Search for explicit emails, so that a factory's record doesn't match by chance.

Freeze time for windowed throttles: the upload limit's test sends 61 requests within a minute against a limit of 60. Set both the panel's zone and the viewer's. The Forge defaults to `Asia/Ho_Chi_Minh`, and the date-group tests run in Hanoi and Berlin.

### Requests and assertions

Start from typed requests, such as `tenant(&forge).index::<PostResource>()`, `FormData` with `.set(Post::title, …)` and `call_page_action::<SettingsPage, PurgeCache>(())`, and use `in_cluster::<C>()` for a resource or page of a cluster. Check the status, message, component and URL before the props: a missing prop can mean an error page, and a 404 can mean a missing membership or another title's record. The framework's `assert_inertia().component` looks for the host's files under `resources/js/pages`, so a panel's pages use Halogen's page assertions.

- `versions` takes the original JSON versions: a cell sends that value as it is, and an action turns it into text. `column_options` searches a relationship cell's options.
- `sort`, `filter`, `sort_relationship` and `filter_relationship` build typed queries, `filter_named` reaches renamed and query filters and `sort_computed` computed columns. Multi-sort, groups, tabs, column searches and cursors take query pairs. Custom and query-builder filters encode their nested constraint, operator, value and `.inverse` keys, and an Or's positions are keyed as objects so that arrays don't collapse to `[]`. Assert scroll and merge metadata for cursors and every record for client tables. Bulk matching runs once with every match and once with excluded keys.
- `save_view` takes a `SavedViewChoice` with the name, default, sharing and layout, `update_view` the ID and `SavedViewChanges`, and `delete_view` the ID. Expect a redirect to the list, and a 404 for a change to someone else's view.
- Form, filter and page options run under the right tenant. Live state sets typed fields, sends the Edit record and checks `assert_set` and `assert_not_set`.
- A write that supports Precognition takes `precognitive()`, or `precognitive_only(columns)` for `Precognition-Validate-Only`, and runs authorization and validation without writing. `assert_precognition_valid()` checks for 204 and `Precognition-Success: true`, and `assert_precognition_invalid(fields)` for 422 and the fields' errors. The shared answers are in `conformance/http/precognition/`.
- Staff post multipart uploads to `/admin/forge/uploads`, accepting JSON, with the resource and field, the optional record and action, or the page with its record's path where it has one. Fake the images and the local or public storage, carry the cookies and keep the returned tokens, nested paths included. Pending uploads wait in `halogen-tmp`.
- The export helpers choose the columns, format and keys. The import helpers take text, bytes or workbooks with their mappings, and the row helpers test a transformation without files or queues. A redirected error bag needs `submitted_from`, and a 422 validation error JSON. Denials follow the role, the membership and the record.

`assert_halogen` reads a full visit and `assert_halogen_partial_reload` a partial response asked for directly, such as a relation manager's `reload(version)` and hand-built reloads of the default view, a widget, a dashboard or a View page, which send `X-Inertia`, `X-Inertia-Version`, `X-Inertia-Partial-Component` and `X-Inertia-Partial-Data`. A `lazy_loaded` table needs `load_table().await` before its records are checked, which merges the deferred records into the page or leaves loaded ones alone.

Both assertions decode the props of a known `PageComponent` and refuse unknown fields. The Forge and Shop enable `contract-checks` in their dev-dependencies, and `halogen:install` writes it for hosts. The feature checks complete props against their definition (`HostPageProps` for a host's pages), partial props one by one, validation errors, flash and the JSON that the global search and form-state helpers read. `reload_only`, `load_table` and `widget_data` validate the merged props by how the original was read. A failure names the test, the page, the read mode, the JSON pointer and the rule. Missing shared props often mean a partial response read as full. Unchecked partial pages are for the kit's own unit tests.

In `rust/halogen/src/testing/page/`, `mod.rs` holds the shared assertions and the other files cover tables, forms, entries, actions, render hooks, toasts and widgets. Prefer the typed resource assertions, the visibility, disabled, label and halt checks, widget data, `saved_views`, `saved_view` and `assert_saved_view_missing`. `equals`, `has_count` and `missing` reach custom, shared, query, group, filter and scroll props that have no typed helper. The role snapshots pin the form and the table.

Go's `halogentest` checks every page, partial reload, flash and JSON it reads, with no feature flag. Start from `halogentest.ResourceAt("/admin/forge/posts")`, whose `Store` and `Update` send JSON, and whose `FormState` and `FormAction(name, state)` build requests for `Send`. An Inertia submission takes `SubmittedFrom(t, page)`, and the page it leads to `FormPage.AssertHasFormErrors`.

`ReadFormPage` pairs with `AssertFormFieldExists`, `AssertFormFieldHidden`, `AssertFormFieldDisabled` and `AssertFormFieldReadOnly`. `ReadRelationManager` reads a manager's table, `CallAction`, `CallBulkAction` and `CallResourceAction` run actions, and `AssertNotified` checks a flashed toast. `AssertCustomProps(t, component, schema, props...)` checks a custom field's, column's, entry's or render hook's props against its `<name>.schema.json`.

### Asynchronous work

Each async feature ships with an assertion over its fake (D35): write and security events, database and broadcast notifications, record broadcasts, queued actions and bulk batches, relation manager runs (`queued_relation_manager_run`), exports, workflow and stepwise imports, discussion notifications and mail. Check that activity is recorded, or not, under the panel it came from. Go's `AssertWriteEvent`, `AssertSecurityEvent` and `AssertActionEvent` in `halogentest` use the `eventtest` fake.

Run the real synchronous queue as well. An import runs its workflow, batch and chunks inline: `rust/halogen-macros/src/import.rs` starts the workflow in `laravel::task::spawn` and awaits the task and its result, which keeps the HTTP frames off the workflow's stack without losing its completion or its errors.

Keep the large generated store, update, batch, chunk and row write futures behind `macro_support::boxed`, and resolve resource slugs once as listeners register, as Redirects does. Inspect an overflow in lldb. Lowering `RUST_MIN_STACK` measures depth against the default 2 MiB, while raising it hides the failure. U64 tracks the framework's task isolation.

An export queues a plan. Before it reads keys in list order, the plan checks panel access, tenant membership, `view_any` and `export` again. It freezes the keys on the files disk in ranges of at most 10,000 (`halogen::export::RANGE_ROWS`), then queues one batch job per range and a callback. `halogen::export::PLAN_TIMEOUT` is 30 minutes. On a lasting denial, a timeout or a storage failure, `failed` sends the initiator an **Export failed** database notification and removes the frozen ranges, and a failed batch sends the same notification.

With `queue::fake`, hand `queue.queued_export_plan::<R, _>()` to `app.job` before looking for the batch with `assert_export_queued` or `queued_export`. Run the jobs and callbacks of `queued_export` and `queued_run` through `app.job` and `app.callback`, changing access or records between the steps. On the sync queue, inspect the file and the notification after the request.

`rust/examples/demo/tests/posts/export.rs` and `rust/examples/demo/tests/audience/export.rs` show both. Moving a moderator to the editors' desk before the plan runs fails it, with no batch and no written keys, and a lasting failure sends **Export failed** and deletes the frozen keys.

Assert `global_search` by role with its typed assertions; `acting_as` supplies the user. `acting_as_staff` or `with_multi_factor_challenge_passed` gives a session that passed MFA. To run the challenge itself, freeze time and use `app_authentication_code` or the mail fake's `email_authentication_code`.

## Browser scenarios

Playwright runs in `conformance/browser/`. The Forge's README covers the setup, and a change to the frontend's inputs needs [the frontend built](#build-output). `backend.ts` picks the application's directory, console binary, catalogs and excluded scenarios by `HALOGEN_BACKEND`.

- For `rust`, the default, run `cargo build -p halogen-demo` in `rust/` with the engine's flags from [Context and deterministic records](#context-and-deterministic-records). The console is under `rust/target/debug` or `CARGO_TARGET_DIR/debug`. SQLite takes a file with `?mode=rwc&journal_mode=wal`.
- For `go`, run `go build` in `go/examples/demo`, whose `demo` binary serves all four engines. CI gives Go a plain SQLite file URL. This backend excludes the scenarios of AI access, OAuth consent and the profile's AI card.

Set the app's `APP_KEY`, an explicit private `DATABASE_URL` and a free `E2E_PORT` from 8001 up. Without the key a request can answer 400. Without the database variable the config refuses to start a server, because `migrate:fresh --seed --force` empties the database. The config starts Reverb at `REVERB_PORT` or 2000 ports above the app, runs a sync queue without Node on `PATH` and logs emailed links to `SERVER_LOG`. `BASE_URL` points at a running, freshly seeded server that has its own Reverb and the matching log.

Start Docker. Each renderer takes the next app port and has four projects named by its ID. The config starts `run-server` 1000 ports above the base port in the Linux image that matches the installed Playwright, whose arm64 build Apple silicon and CI use for the baselines.

1. Run `visual.spec.ts` in the image's Chromium on the untouched seed.
2. Run the same visuals in the image's WebKit.
3. Run the other scenarios in local Chromium.
4. Run `reflow.spec.ts`, `accessibility.spec.ts` and `joined-controls.spec.ts` in the image's WebKit.

`--project=react` selects every React project without swallowing the file arguments after it, and adding `visual.spec.ts` runs both browsers' visuals. A renderer's own cases are tagged `@react`, and foreign tags are excluded. Vendor paths come from the renderer fixture. Untagged behaviour, axe, public hooks and custom elements hold for every renderer.

Every engine and browser keeps the same expectations. Accept a collation difference that an engine defines, as `posts-table.spec.ts` does for alphabetical order. Branch on `browserName` where a browser takes other steps, as the toast scene grants WebKit `clipboard-read` alone, since the click writes without `clipboard-write`. With `isMobile` and `hasTouch`, coarse-pointer targets reach the same 44px.

Prefer `getByRole`, `getByLabel` and `getByText`, and use `data-halogen` selectors only for a hook's contract. The browser's oxlint config enforces `no-raw-locators` with an allowlist of public hooks, which grows only for a contract that warrants it. Raw CSS, tag, `data-slot` and Lucide selectors and per-file disables stay out. `navigation`, `toast`, `records`, `columnHeaders` and `cards` are shared, and computed styles are read with `evaluate` on a located element.

### Visual coverage

Both themes are captured at the touch widths 390 and 768 and the mouse widths 1024, 1280, 1440 and 1920, with compact density at 1440. Before capturing a page, check that every tab, record tabs included, fits its label and stays apart from the next.

The visuals cover authentication, the dashboard and top bar, cards, lists and no matches, the subscriber and comment filters, sheets and selection, Create, Edit with its aside and action bar, View, wizards, repeaters and relation managers, and also action modals, sheets, deletion, the command palette, toasts, errors and the collapsed sidebar.

Full-page windows are sized so that sticky bars settle, and the bars are captured on their own. `compactDensity` sets the shell's root as the panel does. `settle` waits for deferred props, scrolls the remaining skeletons into view and goes back to the top. Docs previews follow the [frame procedure](#renderer-checks-and-screenshots).

The seed's dates follow the day of the run, so time-dependent content is hidden with its geometry kept.

- `dated()` masks `<time>`, the monthly audience growth and this month's writer fees, and `visual.css` fixes the widths of times and makes date inputs' text transparent.
- For `compare_previous`, hide the figure (`dl:has(> dt + dd + dd) > dd:first-of-type > span:first-child`) and the comparison (`dd + dd`), keeping both one line tall, since their windows count from the request's time. The sparkline and the daily charts stay visible, since they count from the day of the run.
- Hide the **Published per week** drawing: its Monday buckets vary by weekday, and a mask leaves an edge visible behind a phone's bottom sheet.
- Hide the category labels with `visibility: hidden` through `data-halogen-chart-labels`, and the comments' date titles through `data-group-row`, as groups have no public hook.

Overlays are captured without the pages behind them, in UTC and en-US, with reduced motion and a CSP bypass for `visual.css`. `csp.spec.ts` checks the enforced policy.

Chromium's baselines live under `__screenshots__/{projectName}/` and WebKit's under `__screenshots__/{projectName}-webkit/`, shared by every engine. Look at the expected, actual and diff images first. Only once a change of appearance is verified as intended, run `npx playwright test --project=react visual --update-snapshots` in `conformance/browser`, review each changed image against the feature and run again without updating. A refactor passes with the baselines unchanged.

### Layout and accessibility

`reflow.spec.ts` walks every page the admin and the Vietnamese editor can reach, at all six widths, in both themes and both browsers. It checks the window's overflow, overlapping controls, unexplained clipping, the forms' alignment and the minimum targets of 24px for a mouse and 44px for a coarse pointer, allowing for intended ellipses, clamping and scrolling. The P72 detail tests measure computed styles at 1440px in both densities and at 390px with touch.

`accessibility.spec.ts` runs axe over each kind of page and overlay in both themes. It also checks non-text contrast, focus through visits, saves, dialogs and deletes, the mouse and touch target sizes and reduced motion.

### Isolation and diagnostics

Scenarios run one after another on the deterministic seed. Each file opens with a comment on its coverage and its mutations. Data a scenario needs is in the seed, mutations use names unique to the run, assertions count the rows they observe, and changed seed records are restored. Staff's `logIn` reaches `/admin/forge`, tenancy scenarios switch to Anvil, and Vietnamese runs at `/login` and `/write/forge/drafts` with labels from `halogen/vi.json` or the portal's catalogs.

Import `test`, `expect`, login, finders, density and the `audit` helpers from `support.ts`. The `errors`, `run` and `renderer` fixtures track failures, unique names and the chosen renderer. A console exception or a Vite request fails the scenario unless a deliberate failure has an explicit matching pattern. WebKit can report a failed load after a visit cancels a request, which the helper allows on that page within one second.

`audit` refuses WCAG 2.2 A and AA violations at every impact level, target size included. A call site excludes a rule only where another check covers it, as the dashboard does with measured targets. Create pages through `browser.newContext`, so that axe can open another page, and scroll lazy charts, managers and View entries into view before waiting on them.

Read `test-results` beside the fixtures' output for the expected, actual and diff images, and run `npx playwright show-trace <trace.zip>` for a retained trace. On CI, download the failed leg's `e2e-traces-<n>` artifact by its zero-based matrix index.

## Finish the authorized lane

Stop only the processes you started. Never modify or serve `~/Workspaces/laravel-rust`, use port 8000 or write the `laravel` database. The maintainer's `--kill-others` group can end the app when a child dies. Use private test databases, and drop them and their numbered copies at the end.

Match each check to its behaviour: pure logic, compile-time bounds, shared HTTP answers, permitted and denied requests, invalid input and package rules with no place in The Forge, each at its layer. An owned resource gets its isolation, ownership and smoke coverage, and a shared opt-out is documented. Async work has its fake's assertion and its write origin checked, and pages their typed helpers. Parity declarations and both known-missing lists stay true.

A wire change runs the three contract suites. Review generated sources, snapshots, scenes and intended visuals together with their inputs. Check the renderers and the semantic browser scenarios on the engines a change touches, and rewrite the pages and maps it affects whole. Docs run `docs_pages` and the Shop targets that hold the affected samples, Go pages Go Shop's vet, tests and scene checks, and a preview change a reviewed generation, a clean rerun of `docs_previews` and the renderer's previews test. Work on prose alone runs the documentation checks that cover it.

For a full verification, prepare the embedded outputs and run these from each toolchain's root.

- Rust, with `CARGO_PROFILE_DEV_DEBUG=line-tables-only` as in CI: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast` and `cargo machete`.
- Go: `gofmt -l .`, `go vet ./...`, the lint and vulnerability tools above and `go test ./...`, then vet and the tests of each example and of the Redirects module on their own, on SQLite and PostgreSQL.
- At the repository's root: `npm run build`, `npm run check`, `npm run types:check` and `npm test`, with the budgets and browser checks that apply. CI covers all four engines and both browsers.

Restore the outputs that CI owns after the last browser check. The contract and its copies, generated types, the corpus, role snapshots, scenes and reviewed baselines are committed with the sources that need them.
