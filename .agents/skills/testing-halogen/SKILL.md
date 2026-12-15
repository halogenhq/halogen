---
name: testing-halogen
description: Verify Halogen's Rust and Go packages and applications, the shared contract, HTTP cases, builder parity, renderer conformance, Shop samples and previews, Forge feature tests, Precognition, tenant isolation, async fakes and export failures. Use for CI checks, benchmark baselines, generated sources, browser scenarios in Chromium and WebKit on all four engines, accessibility, screenshots and local verification.
---

# Verifying Halogen

Begin with what a user can observe. An answer that both editions owe the user is a shared HTTP case. Behaviour that one language shows is a test of that language, beside the magazine feature that uses it. A [package fixture](#package-fixtures-for-panels-tenancy-and-extensions) is for behaviour that has no place in The Forge, and pure logic is tested in its own package. `AGENTS.md` decides where each test goes. Before testing a change to the sources of an embedded file, [prepare the embedded files](#build-output).

Read the implementation beside `docs/rust/testing/index.md` and the helper inventory in `docs/rust/testing/reference.md`. The kit's prelude holds the traits whose methods tests call and `FormData`, as laravel-rust's test prelude holds its own traits, and every other type and function is imported from `halogen::testing`. Load `testing-laravel-rust-apps` for `#[laravel::test]`, factories, `acting_as`, fakes, `app.job`, `app.callback` and `freeze_time`. For Go, read `writing-halogen-go-packages` and the `docs/testing.md` of the resolved `go.laravel.com` module, on `laraveltest.New`, `RefreshDatabase`, `SeedOnce`, `ActingAs` and `webtest`.

## Find the workspace

- Cargo runs in `rust/`. The workspace holds `Cargo.toml`, `Cargo.lock`, the crates `halogen`, `halogen-schema`, `halogen-macros` and `halogen-react`, and two apps: The Forge in `examples/demo` and Shop in `examples/shop`, whose docs samples compile in the crates under `examples/shop/docs`.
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
| Samples | Shop's docs crates, `examples/shop/docs/<group>`, compile the variants in their libraries and run the test samples on the seeded shop in their `samples` targets, Shop's `tests/compile_fail/` holds the rejected ones, beside Go Shop's `docs/` packages | `cargo test -p halogen-shop-docs-<group>`, `cargo test -p halogen-shop --test compile_fail`, and `go vet ./...` followed by `go test ./docs/...` in Go Shop |
| Preview scenes | The scene mapping of Shop's previews crate, committed JSON, the React frame and Go's comparison with the same scene IDs | `cargo test -p halogen-shop-docs-previews`, `npm test --workspace @halogenhq/react -- previews`, `go test ./tests/scenes` in Go Shop |
| Domain behavior | Each Forge's `tests/<area>` with an explicit `DATABASE_URL` for the engine under test | `cargo test -p halogen-demo` or add `--test posts`, and `go test ./...` or `go test ./tests/posts` in Go Forge |
| Frontend | Vitest in Node for core and jsdom for the renderer, plus each workspace's TypeScript checks and page-map proofs | `npm test` and `npm run types:check` |
| Static checks | Framework boundaries, unused dependencies, dependency rules, generated props, formatting, lint and Go analysis | `npm run check`, `cargo machete`, `cargo deny check`, `go tool -modfile=tools/go.mod golangci-lint run ./...` (govet among its linters) and `go tool -modfile=tools/go.mod govulncheck ./...` |
| Browser and database behavior | Both Forges on PostgreSQL, MySQL, MariaDB and SQLite, with Chromium and WebKit coverage as described under [Browser scenarios](#browser-scenarios) | `npx playwright test` in `conformance/browser` |

`npm run check` reads the bundle in `packages/react/dist/panel`, so build first. The root check runs the neutrality gate, Knip and `props:check`, which regenerates the `.schema.d.ts` files of the demo, Redirects and Shop with json2ts and fails on a difference, and then each workspace's check. Those cover formatting, lint, strings, the absence of agent attributes and replaced libraries, registry files, values and browser selectors, with neither Cargo nor Go. The root `types:check`, `test` and `build` run each workspace's script of the same name.

CI installs cargo-machete, cargo-deny, cargo-nextest and cargo-hack at pinned versions with taiki-e/install-action, and `cargo install <tool> --locked` installs one locally. `rust/Cargo.toml`'s `[workspace.metadata.cargo-machete.renamed]` table tells cargo-machete that `laravel` is the library of `laravel-rust`, and `rust/deny.toml` holds the licences, sources and advisories of the workspace and the bans of halogen's own graph: no database driver and no renderer. Go keeps its tools in `go/tools/go.mod` and `go/tools/go.sum`, and `go get -tool -modfile=tools/go.mod <module>@<version>` updates one; `go/.golangci.yml` serves the module and the three example modules.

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

Trybuild's expected diagnostics hold the compiler's and the framework's wording, so they come from the toolchain that `rust/rust-toolchain.toml` pins and the committed `rust/Cargo.lock`: bless them there alone with `TRYBUILD=overwrite`, and keep the wording even when a move changes only a source path. The compile-fail tests are `ui_compile_fail` in both crates' `tests/ui.rs`, beside their `ui_pass`, and Shop's `compile_fail`; the full matrix's framework legs leave them out with a nextest filter.

### Build output

Tests use the bundle, the catalogs and the stubs built from the sources under test. `npm run copies` builds every npm workspace and writes the copies that each backend embeds or serves:

| Source | Rust copy | Go copy |
|---|---|---|
| `packages/react/dist/panel` | `rust/halogen-react/dist` | `go/react/dist` |
| `packages/core/lang/en.json` | `rust/halogen/resources/lang/en.json` | `go/lang/en.json` |
| `rust/halogen-react/stubs` | | `go/react/stubs` |
| `rust/examples/demo/resources/lang/halogen` | | `go/examples/demo/resources/lang/halogen` |

The demo's `build` writes `rust/examples/demo/public/build` into an empty directory: `halogen/theme.css` from `build:theme`, and the asset module `halogen-extensions.js` with its `halogen/*.js` chunks from `build:halogen`; the Go Forge's `public/build` links to it. CI alone commits these copies, so agent branches and pull requests never carry them. `npm run copies:check` compares each copy with its source, the contract's two copies included, which a contract change commits itself.

#### Local tests

After `npm ci`, run `npm run copies` and `npm run check` at the repository's root. The Rust binary embeds the bundle when it builds, and `APP_DEBUG=true` makes it read the bundle from disk instead; `npm run watch --workspace @halogenhq/react` writes into `rust/halogen-react/dist`. Keep the copies through the feature and browser tests, then put the committed ones back right before committing with `npm run copies:restore`, which also removes added chunks.

#### What CI tests

CI (D73) runs `.github/workflows/ci.yml` on each pull request and each push to `main` or a release branch, and its `ci` job, which needs every other job, is the only required check (D72). A `changes` job reads the areas that a pull request changes against its merge base, and each job runs only for its areas; a push, and a change to CI itself, runs them all.

- `frontend` runs `npm ci` and `npm run copies` once and uploads the copies as the `copies` artifact, which every backend job below downloads in place of the committed ones. It then runs `copies:check`, holds the Redirects plugin's stylesheet to its sources, and runs `npm run check`, `types:check`, `npm test` and size-limit.
- `rust-lint` runs rustfmt, clippy on the workspace two units at a time, since four of Shop's docs crates or previews' targets at once could outgrow a hosted runner, and on halogen without its default features, cargo-machete, the API docs with `-D warnings`, cargo-deny and `cargo package` of the published crates.
- `rust-test` builds and runs the tests of one package group per leg with cargo-nextest in the `ci` profile, which drops debug info, since one build of the whole workspace's tests outgrows a hosted runner: the crates with the Redirects plugin and their doctests, Shop with its docs samples, and The Forge, each on PostgreSQL 18. The Shop leg runs each docs crate in a build of its own, since each expands up to about 20 resources and together they outgrow the runner, and then the previews' crate two targets at a time. trybuild's cases run on the toolchain that `rust-toolchain.toml` pins. `--no-fail-fast` lets every test finish, so read the final list.
- `go-lint` runs gofmt, `go mod tidy -diff`, golangci-lint and govulncheck over the four Go modules in one job. `go-test` runs the module's tests, and Shop's smoke cases and The Forge's and Redirects' tests on SQLite and on PostgreSQL 18.
- `docs` checks the links offline with lychee and runs `docs_pages`.
- `e2e` runs the browser suite when the pull request carries the `e2e` label, as described under [Browser scenarios](#browser-scenarios).

`.github/workflows/full.yml` runs the full matrix nightly (`nightly.yml`) and on each push to a release branch: The Forge's and Redirects' tests of both editions, Rust Shop's tests with its docs crates one by one (without the previews) and Go Shop's smoke cases on PostgreSQL 15 and 19, MySQL 8.4 and 9.7, MariaDB 10.11 and 12.3 and SQLite, one package's tests at a time, with one test thread on SQLite (U31); each framework's latest release, when it is newer than the lock file's or `go.mod`'s, and its `0.x` branch, whose failures don't fail the run; the browser suite on every engine with WebKit; the published crates on their `rust-version` with cargo-hack; the plugin crate and Go module that each Shop's `make:halogen-plugin` writes, tested outside the host on SQLite; the skeleton of laravel-rust's floor with Halogen installed and a resource generated; `npm audit`; and the docs' links on the web.

The bench (`.github/workflows/bench.yml`) runs weekly and by hand, at 10,000 rows unless a dispatch names other scales. Each engine's Rust report is compared with the previous passing report of that engine, which dawidd6/action-download-artifact fetches, and a regression past `report.rs`'s tolerances fails the run; a dispatch without the comparison makes the next baseline after an intended cost. The Rust reports and the Go numbers are the run's artifacts.

#### What CI commits

On a push to `main` that changes the copies' sources or The Forge's binary, `.github/workflows/build.yml` runs `npm run copies` and `copies:check` on main's latest commit and commits the copies as Halogen Bot with `[skip ci]`; runs queue in order, and a push that races a merge fails while the merge's own run builds next. A successful build deploys [demo.halogenhq.dev](https://demo.halogenhq.dev) through `.github/workflows/deploy.yml`. Both workflows also run by hand on `main`. The [documentation site](https://halogenhq.dev) deploys by hand, outside this repository.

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

Rust's `halogen::testing::HttpCases` is a target's own harness on libtest-mimic, so the target sets `harness = false` and its `main` returns the exit code of `run(app)`. `read(directory)` validates the format when `contract-checks` is on, `only(area)` and `except(area)` pick the directories, `known_missing(path)` lists the cases that the app doesn't pass yet, and `acting_as_first(User::role)` signs a persona in as the first seeded member, past the multi-factor challenge. Each case is a test named by its path, with a database of its own, and the arguments are libtest's, as `-- lists/`. `rust/examples/demo/tests/conformance.rs` runs the cases outside `smoke/` with `seed_once(app::seeders::database)` and a fixed `APP_KEY` for the seed's encrypted data, and Rust Shop's runner is `rust/examples/shop/tests/smoke.rs`.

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

Load `writing-halogen-docs` and its Shop reference for the pages' structure, the domain data and the samples' conventions. A Rust sample is a region of a Shop file between `//#region <id>` and `//#endregion <id>`, which its page includes with `::include[<file>#<id>]`: a variant of the reader's app in a docs crate's `docs/<group>/src/<page>.rs`, a test or a discovered declaration in its `docs/<group>/tests/samples/<page>.rs`, or a rejected program in `tests/compile_fail/`. Each docs section has a crate, forms, tables and resources three, so that none expands more than about 20 resources. The libraries build no tests, so a test sample is a file of a crate's `tests/`. `src/lib.rs` includes `README.md` and `rust/halogen/README.md`, whose fences `cargo test -p halogen-shop --doc` runs. The Forge supplies the domain tests, and Shared pages have no Rust or Go samples and no previews.

`rust/examples/shop/tests/docs_pages.rs` reads the pages with pulldown-cmark and their front matter with serde-saphyr, without a database. It checks front matter, navigation, the outline, links and anchors, rejected words, the frozen samples and both Shops' includes and regions. No page holds a `rust` or `go` fence. Each Rust page has a Go counterpart with the same ordered H2 and H3 anchors, a permitted Rust-only mark or a phased entry in `docs/go/known-missing.json`. Its page includes every Rust region, and no region under a library's `src/` holds a test. Every Go region takes the ID of a Rust region that its page includes.

An include's `meta` takes `title` and `preview`, once each. A `preview` holds nonempty alt text, names a region under a library's `src/` and needs a committed scene, and a rejected sample has none. Keep double quotes and backslashes out of the values.

### Go Shop's samples and scenes

Go Shop's samples are packages under `go/examples/shop/docs/<section>/<page>/`, such as `admin` and `tests`. Each region is marked with `//#region <id>` and `//#endregion <id>`, under the ID of the Rust region it translates. `go vet ./...` and `go test ./...` in Go Shop compile the samples, run their tests and run the smoke cases. The tests that no page includes run in `tests/samples`, one file for each page.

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

The crate `rust/examples/shop/docs/previews` has a test target per section, `tests/<section>.rs`, and one each for the infolists' text entry and the tables' text column and text formatting, so that no target expands more than about 20 resources. A target's `scenes()` maps each previewed region of its pages to the builder that the region shows, through the docs crate's library, and `previewed()`, in `tests/common/mod.rs`, reads the regions that the Rust pages include with a `preview`. The two sets are equal, so a new preview needs its entry, such as `form_scene(forms_fields::text_input::usage::form(Form::new()))` for `forms/text-input/1` in `tests/forms.rs`.

| Section | Scene and record selection |
|---|---|
| Forms and layouts | `form_scene` over the sample's form. Edit shows the first record after `format_states`. An input with no records starts on an empty Create form. |
| Tables | `list_scene` over a resource. Show all sample records unless illustrating an empty state. |
| Infolists | `infolist_scene` over a resource. Show the first record with repeatable View states. |
| Actions | `action_scene` opens the first action's modal or confirmation through the runner. Use the last sample record, an open order for order actions, or the list header for resource actions. |
| Widgets | `widget_scene` over database-free stats, stat arrays, a stats overview or chart content, including supported `Result` wrappers. |
| Resources | `resource_page_scene` with the resource's header builders and an explicit View, Edit, Create or Index. View uses the first record and Edit the last. |
| Notifications | `notification_scene` serializes the toast that a builder makes, without delivering it. |

`preview!`, in `tests/preview/mod.rs`, wraps a free table or infolist builder in a resource with the model's Shop policy, so that relation names resolve. A relationship column or entry binds only inside a resource's `table` or `infolist`, so a sample with one is a method of a resource.

`Sample` supplies records from the seed, loaded options and relationship labels by path, nested values such as `items.product_id` and `page.product.product_id` included. Repeatable entries wrap their items as `{ "values": …, "urls": {} }`. For a list, `list_state` applies the sort levels, grouping, filters and the tab badges asked for, and `chosen_query` shows a sort or grouping the user picked. Break ties by a stable key, and give date groups, query filters and tab predicates explicitly: the frame makes no database query or server visit, so the groups and counts must be in its props.

`cargo test -p halogen-shop-docs-previews`, or `--test <target>` for one section, compares semantic JSON, writes changed or missing scenes, removes its pages' obsolete ones and fails on drift. Its `missing` check walks named fields, columns and entries through layouts against the top-level keys of Edit, View or the first row of a list. Nested containers and later rows are yours to inspect. Create forms, empty lists, action inputs, widgets and toasts skip the value check.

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
| `api_panels.rs` | API or MCP without a UI, missing browser routes and assets, rejected panel configurations, OpenAPI 3.1 output and page actions with input and scope checks. |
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
| `schema_pages.rs` | Slugs, navigation and access for a shared page, panel-specific header action visibility and execution, headings, widgets, paginated `TableSource` queries and limits, and live state. |
| `store_resources.rs` | In-memory stores, lists and pages under their policies, the version check's opt-out, collection runs, saved files after listener failure, store capabilities and impersonation boot checks. |
| `tenant_domain.rs` | Tenant hosts, invalid domains, missing or inaccessible titles, default redirects, full Inertia navigation across hosts, login on the panel host and a route prefix confined to one panel. |
| `tenant_isolation.rs` | `assert_tenant_isolation` passes for a scoped pitch store. A `should_panic` test checks that it identifies a leaked Anvil pitch when the store ignores the tenant. |
| `themes.rs` | Preset asset URLs and delivery, stylesheet and color order, density overrides, duplicate IDs and unavailable assets. |

A request picks its tenant with `app.halogen().tenant(&FORGE)` or an explicit URL, and the second panel with `panel::<Write>()` before the tenant. An Inertia visit sends `X-Inertia` and the panel's asset version, which `app.halogen::<User>().asset_version().await` reads, or it earns a 409. A write that returns a page uses `submitted_from`, and one that returns JSON accepts `application/json`. Carry cookies through the redirects to a Halogen page before checking a flashed toast with `assert_notified`.

`StoredRecords` reads the records under every scope. Halogen implements `HasKey` for Laravel's models and `StoredRecords` for serializable models, over the model's table on its connection. Fixture rows may supply `HasKey` and implement `StoredRecords` when a test needs unscoped reads, as the pitch store does.

An extension's crate tests without a host. `assert_plugin_conforms::<U, P, R>()` checks a plugin, or `assert_plugin_conforms_in::<P, R, _, _>(panel)` in a panel of its own. Feature tests build on `plugin_app(base_path, panel)`, `FixtureUser` and `sqlite::memory:`, in a target that names nothing of an application crate: laravel-rust collects the `#[laravel::auth::page]`s that a binary links, and refuses to start an application that routes none of them. A theme uses `assert_theme_conforms::<T, R>()`.

## Domain tests in The Forge

Pick the magazine's record and the area that owns the behaviour. Each Forge's README keeps its persona, login, layout, coverage and first-use inventories in line with the tests, and `halogen-components` says where a feature belongs. A resource local to a test is only for misuse, a hostile configuration, a race or a security opt-out. Pure `TableSource` logic stays in `rust/halogen/src/table/source.rs`.

Rust has a test crate per area in `rust/examples/demo/tests/`, each with its `main.rs`, topic files and shared support, and Go has packages under `go/examples/demo/tests/` over `tests.New`. Both cover activity, audience, comments, events, media, pages, panel, portal, posts, smoke, staff, taxonomy and tenancy, and Go adds actions, console, domains, fields, plugins, security and stores. Each Forge has a conformance runner.

| Rust tests under `rust/examples/demo/tests/` | Start here for |
|---|---|
| `panel/boot_check.rs` and `panel/doctor.rs` | Panel ID ordering, duplicate or nested panel actions, social login configuration, nullable cursors and required indexes |
| `portal/sign_up.rs` and `portal/submit_for_review.rs` | Registration events, password mismatch, verification and the same action placed on different resources in the two panels |
| `portal/` and `tenancy/membership.rs` | Magazine login, drafts, waiting and registration, switching titles and inaccessible titles |
| `tenancy/isolation.rs` and `tenancy/ownership.rs` | Foreign records, forged ownership and related keys across title-owned resources, and the title that a save's queued reindex knows |
| `activity/page.rs` and `posts/discussions.rs` | The title recorded for a write and membership at mention and notification delivery |
| `posts/uploads.rs`, `events/slides.rs`, `events/speakers.rs` and `audience/issues.rs` | Covers, content images, meetup slides, nested headshots and sponsor logos |
| `posts/table.rs` and `comments/queue.rs` | Weekly groups, multi-sort, tabs, moderator-zone day groups and cursor scroll |
| `audience/subscribers.rs` and `taxonomy/categories.rs` | Lazy tables, column search, builder segments, counts, exclusions and queued unsubscribe, plus client sorting and search |
| `posts/saved_views.rs` and `comments/saved_views.rs` | Private, shared and default views scoped by title |
| `export.rs` and `import.rs` under `posts/` and `audience/` | Files, rows and background workflows |
| `pages/dashboard.rs` and `pages/calendar.rs` | Dashboards and shared Calendar handlers |

`assert_resource_smoke` runs for the roles a resource allows, and the other roles' denials are asserted; Go's is `halogentest.AssertResourceSmoke` in the Forge's `tests/tenancy/smoke_test.go`. A new resource or helper joins the smoke coverage and the README's maps. `install.rs` runs the installer and the generators over fixtures, generating a renderer, a theme and a panel among them. Redirects checks its custom element's notice with `assert_plugin_conforms` across renderers.

Each Rust area includes `#[path = "../support/mod.rs"] mod support;`, which supplies `forge`, `anvil`, verified staff, the `Masthead` matrix of roles, `draft`, `pending_comment`, `new_post`, `script_nonce`, query listeners and a failing notification store. The kit supplies the rest: staff act through `acting_as_past_challenge`, since the admin panel asks them for a second factor.

### Context and deterministic records

Staff reach `/admin/forge` through `tenant(&forge)`, while login, MFA, confirmation and the end of an impersonation stay under `/admin`. Admins reach every title, and other users need a membership. An owned record gets its publication explicitly, or recycles it across nested factories, or a factory may create another title and leave the expected list empty. Scope Go's slug lookups to a title as well: both titles may share a section's or a tag's slug, and PostgreSQL promises no row order.

Outside a request, `app.halogen::<User>().tenant(&forge).scope(async || …)` gives the context for direct resource methods, the URLs of resources, pages and actions, and `QueuedImport::store`. `export_rows`, `export_rows_with` and `import_row` enter the test panel's context themselves. `Workplace` restores the panel, the tenant and the write origin for jobs, callbacks and workflow steps, so `app.job`, `app.callback`, `run_import_workflow` and `deliver_discussion_notification` need no other scope, and the host's jobs inherit the hidden context.

The admin's smoke tests recycle records under the default tenant and panic without one. `assert_tenant_isolation` tests isolation against a foreign row, and `assert_tenant_owns` tests creates with a forged owner or foreign related IDs. Reach the rows that a default hides by clearing the filters and checking the tabs. The coverage map explains each shared resource, such as staff, meetups, venues, agenda items and redirects. Saved views and widget caches stay per tenant. Portal tests use `panel::<Write>().tenant(&forge)`, Vietnamese and `acting_as` without MFA. Shared actions run in both panels and refuse a run outside their registration.

Set `DATABASE_URL` explicitly. Rust defaults to PostgreSQL; MySQL and MariaDB take `--no-default-features --features mysql` with `mysql://` or `mariadb://`, and SQLite takes `--no-default-features --features sqlite` with a private file URL ending in `?mode=rwc`. With laravel-rust 0.3.0 (U31), `refresh_database` leaves the named database alone, and the server's user needs permission to create the test databases. Parallel SQLite tests use numbered copies beside the file. Go's `RefreshDatabase` uses numbered copies on a server and gives each client its own database for `sqlite::memory:`.

The posts' full-text tests skip MySQL and MariaDB, since InnoDB indexes committed rows and the tests run in transactions (U49). Check NULL-last ordering, accent and case folding on those engines, SQLite's ASCII case folding (D41), date buckets, grouping, cursors and saved views. Search for explicit emails, so that a factory's record doesn't match by chance.

Freeze time for windowed throttles: the upload limit's test sends 61 requests within a minute against a limit of 60. Set both the panel's zone and the viewer's. The Forge defaults to `Asia/Ho_Chi_Minh`, and the date-group tests run in Hanoi and Berlin.

### Requests and assertions

Start from typed requests, such as `tenant(&forge).index::<PostResource>()`, `FormData` with `.set(Post::title, …)` and `call_page_action::<SettingsPage, PurgeCache>(())`, and use `in_cluster::<C>()` for a resource or page of a cluster. Name a field by its column or its input's key, and otherwise by a `FieldPath`: `FieldPath::item(Meetup::speakers, Speaker::headshot)`, `FieldPath::block(Issue::sections, IssueSection::sponsor, SponsorBlock::logo)` or `FieldPath::relationship(Post::tags)`. An entry takes a column or an `EntryName`, as `EntryName::relationship(Post::user, User::name)` or `EntryName::computed("word_count")`. No helper takes a field's name as text; filters, computed columns, saved views and toast actions go by the names that declare them. To save an edit form as the user opened it, change what the test needs on the page's `submitted()`, which carries the record's version. Check the status, message, component and URL before the props: a missing prop can mean an error page, and a 404 can mean a missing membership or another title's record. The framework's `assert_inertia().component` looks for the host's files under `resources/js/pages`, so a panel's pages use Halogen's page assertions.

- `versions` takes the original JSON versions: a cell sends that value as it is, and an action turns it into text. `column_options` searches a relationship cell's options.
- `sort`, `filter`, `sort_relationship` and `filter_relationship` build typed queries, `filter_named` reaches renamed and query filters and `sort_computed` computed columns. Multi-sort, groups, tabs, column searches and cursors take query pairs. Custom and query-builder filters encode their nested constraint, operator, value and `.inverse` keys, and an Or's positions are keyed as objects so that arrays don't collapse to `[]`. Assert scroll and merge metadata for cursors and every record for client tables. Bulk matching runs once with every match and once with excluded keys.
- `save_view` takes a `SavedViewChoice` with the name, default, sharing and layout, `update_view` the ID and `SavedViewChanges`, and `delete_view` the ID. Expect a redirect to the list, and a 404 for a change to someone else's view.
- Form, filter, page and dashboard options (`options`, `filter_options`, `page_options`, `dashboard_options`) run under the right tenant. Live state sets typed fields, sends the Edit record and checks `assert_set` and `assert_not_set`.
- A write that supports Precognition takes `precognitive()`, or `precognitive_only(columns)` for `Precognition-Validate-Only`, and runs authorization and validation without writing. `assert_precognition_valid()` checks for 204 and `Precognition-Success: true`, and `assert_precognition_invalid([Post::title])` for 422 and an error on each named field, or `assert_precognition_link_invalid()` for a relation manager's link. The shared answers are in `conformance/http/precognition/`.
- Upload for a resource's form with `upload::<R>(field, file)` and `edit_upload::<R>(key, field, file)`, for an action's modal with `action_upload::<R, A>(key, field, file)`, and for a page's form with `page_upload` and `record_page_upload`. Fake the images and the local or public storage. Read the token with `assert_upload_token()` and send it with the upload's cookies, since it belongs to that session, or check a refusal with `assert_upload_invalid()`. Pending uploads wait in `halogen-tmp`.
- The export helpers choose the columns, format and keys. The import helpers take text, bytes or workbooks with their mappings, and the row helpers test a transformation without files or queues. A redirected error bag needs `submitted_from`, and a 422 JSON, which `assert_halogen_invalid([Comment::status])` reads. Denials follow the role, the membership and the record.

`assert_halogen` reads a full visit and `assert_halogen_partial_reload` a partial response asked for directly, such as `action_modal`'s, a relation manager's `reload(version)` and hand-built reloads of the default view, a widget, a dashboard or a View page, which send `X-Inertia`, `X-Inertia-Version`, `X-Inertia-Partial-Component` and `X-Inertia-Partial-Data`. The version is `app.halogen::<User>().asset_version().await`. A `lazy_loaded` table needs `load_table().await` before its records are checked, which merges the deferred records into the page or leaves loaded ones alone.

Both assertions decode the props of a known `PageComponent` and refuse unknown fields. The Forge and Shop enable `contract-checks` in their dev-dependencies, and `halogen:install` writes it for hosts. The feature checks complete props against their definition (`HostPageProps` for a host's pages), partial props one by one, validation errors, flash and the JSON that the global search and form-state helpers read. `reload_only`, `load_table` and `widget_data` validate the merged props by how the original was read. A failure names the test, the page, the read mode, the JSON pointer and the rule. Missing shared props often mean a partial response read as full. Unchecked partial pages are for the kit's own unit tests.

In `rust/halogen/src/testing/page/`, `mod.rs` holds the shared assertions and the other files cover tables, forms, entries, actions, render hooks, toasts and widgets. Prefer the typed resource assertions, the visibility, disabled, label and halt checks, widget data, `saved_views`, `saved_view` and `assert_saved_view_missing`. `equals`, `has_count` and `missing` reach custom, shared, query, group, filter and scroll props that have no typed helper. The role snapshots pin the form and the table.

Go's `halogentest` checks every page, partial reload, flash and JSON it reads, with no feature flag. Start from `halogentest.ResourceAt("/admin/forge/posts")`, whose `Store` and `Update` send JSON, and whose `FormState` and `FormAction(name, state)` build requests for `Send`. An Inertia submission takes `SubmittedFrom(t, page)`, and the page it leads to `FormPage.AssertHasFormErrors`.

`ReadFormPage` pairs with `AssertFormFieldExists`, `AssertFormFieldHidden`, `AssertFormFieldDisabled` and `AssertFormFieldReadOnly`. `ReadRelationManager` reads a manager's table, `CallAction`, `CallBulkAction` and `CallResourceAction` run actions, and `AssertNotified` checks a flashed toast. `AssertCustomProps(t, component, schema, props...)` checks a custom field's, column's, entry's or render hook's props against its `<name>.schema.json`.

### Asynchronous work

Each async feature ships with an assertion over its fake (D35): write and security events, database and broadcast notifications, record broadcasts, queued actions and bulk batches, relation manager runs (`queued_relation_manager_run`), exports, workflow and stepwise imports, discussion notifications and mail. The traits on laravel-rust's fakes are verb phrases, such as `AssertsQueuedActions`, `AssertsHalogenBroadcasts` and `AssertsDatabaseNotifications`, and a new one follows them. Check that activity is recorded, or not, under the panel it came from with `assert_activity_logged` and `assert_activity_not_logged` on the test panel, whose predicate asks `entry.changed(Post::title)`. Go's `AssertWriteEvent`, `AssertSecurityEvent` and `AssertActionEvent` in `halogentest` use the `eventtest` fake.

Run the real synchronous queue as well. An import runs its workflow, batch and chunks inline: `rust/halogen-macros/src/import.rs` starts the workflow in `laravel::task::spawn` and awaits the task and its result, which keeps the HTTP frames off the workflow's stack without losing its completion or its errors.

Keep the large generated store, update, batch, chunk and row write futures behind `macro_support::boxed`, and resolve resource slugs once as listeners register, as Redirects does. Inspect an overflow in lldb. Lowering `RUST_MIN_STACK` measures depth against the default 2 MiB, while raising it hides the failure. U64 tracks the framework's task isolation.

An export queues a plan. Before it reads keys in list order, the plan checks panel access, tenant membership, `view_any` and `export` again. It freezes the keys on the files disk in ranges of at most 10,000 (`halogen::export::RANGE_ROWS`), then queues one batch job per range and a callback. `halogen::export::PLAN_TIMEOUT` is 30 minutes. On a lasting denial, a timeout or a storage failure, `failed` sends the initiator an **Export failed** database notification and removes the frozen ranges, and a failed batch sends the same notification.

With `queue::fake`, hand `queue.queued_export_plan::<R, _>()` to `app.job` before looking for the batch with `assert_export_queued` or `queued_export`. Run the jobs and callbacks of `queued_export` and `queued_run` through `app.job` and `app.callback`, changing access or records between the steps. On the sync queue, inspect the file and the notification after the request.

`rust/examples/demo/tests/posts/export.rs` and `rust/examples/demo/tests/audience/export.rs` show both. Moving a moderator to the editors' desk before the plan runs again fails it for good: it sends **Export failed** and deletes the frozen keys.

Assert `global_search` by role with its typed assertions.

`acting_as` signs a user in without a session of their own, and `acting_as_past_challenge`, on requests, form actions and form states, adds the session that a passed multi-factor challenge leaves. To run the challenge itself, keep the login's cookies, freeze time and use `app_authentication_code` or the mail fake's `email_authentication_code`.

With halogen's `testing` feature, which the demo's dev-dependencies enable beside `contract-checks`, the kit stands in for the parties whose keys sign what the panel verifies. `FakeAuthenticator` answers a passkey's ceremonies from the options that the panel sent, at the relying party of `APP_URL`, and `FakeIdentityProvider` signs ID-JAGs and gives the JWK set to serve at the trusted URI with `client::fake()`. The crate's own tests build both without the feature.

## Browser scenarios

Playwright runs in `conformance/browser/`. The Forge's README covers the setup, and a change to the frontend's inputs needs [the copies built](#build-output). `backend.ts` picks the application's directory, console binary, catalogs and excluded scenarios by `HALOGEN_BACKEND`.

- For `rust`, the default, run `cargo build -p halogen-demo` in `rust/` with the engine's flags from [Context and deterministic records](#context-and-deterministic-records). The console is under `rust/target/debug` or `CARGO_TARGET_DIR/debug`. SQLite takes a file with `?mode=rwc&journal_mode=wal`.
- For `go`, run `go build` in `go/examples/demo`, whose `demo` binary serves all four engines. CI gives Go a plain SQLite file URL. This backend excludes the scenarios of AI access, OAuth consent and the profile's AI card.

Set the app's `APP_KEY`, an explicit private `DATABASE_URL` and a free `E2E_PORT` from 8001 up. Without the key a request can answer 400. Without the database variable the config refuses to start a server, because `migrate:fresh --seed --force` empties the database. The config starts Reverb at `REVERB_PORT` or 2000 ports above the app, runs a sync queue without Node on `PATH` and logs emailed links to `SERVER_LOG`. `BASE_URL` points at a running, freshly seeded server that has its own Reverb and the matching log.

The screenshots come from Playwright's Linux image of the installed release, whose arm64 build Apple silicon and CI's arm64 runners both run. CI runs the whole suite inside the image. A local run needs Docker: the config starts `run-server` from the image 1000 ports above the base port, and the projects that need the image connect to it. Each renderer takes the next app port and has four projects, named after its ID and run in this order:

1. `react-visual-chromium` runs `visual.spec.ts` in the image's Chromium on the untouched seed.
2. `react-visual-webkit` runs the same visuals in the image's WebKit.
3. `react-chromium` runs the other scenarios in Chromium, local outside CI.
4. `react-webkit` runs `reflow.spec.ts`, `focus-and-announcements.spec.ts` and `joined-controls.spec.ts` in the image's WebKit.

`--project` takes names and `*` patterns, such as `--project='*-chromium'` for both Chromium projects, and a project sets its renderer through the `renderer` option, which names the vendor paths. A renderer's own cases are tagged `@react`, and foreign tags are excluded. Untagged behaviour, axe, public hooks and custom elements hold for every renderer.

CI's `e2e.yml` builds each Forge once on arm64, the Rust Forge with every engine's driver, and runs the suite in four shards a leg, each with its own Forge and database, in the image. A pull request labelled `e2e` runs both Forges on PostgreSQL in Chromium, visuals included. The full matrix runs both on PostgreSQL, MySQL, MariaDB and SQLite, with the visuals, `reflow.spec.ts`, `accessibility.spec.ts` and WebKit's projects on PostgreSQL alone, since they don't depend on the engine. The shards' blob reports merge into one HTML report, `playwright-report`, each test tagged with its backend and engine.

Every engine and browser keeps the same expectations. Accept a collation difference that an engine defines, as `posts-table.spec.ts` does for alphabetical order. Branch on `browserName` where a browser takes other steps, as the toast scene grants WebKit `clipboard-read` alone, since the click writes without `clipboard-write`. With `isMobile` and `hasTouch`, coarse-pointer targets reach the same 44px.

Prefer `getByRole`, `getByLabel` and `getByText`, and use `data-halogen` selectors only for a hook's contract. The browser's oxlint config enforces `no-raw-locators` with an allowlist of public hooks, which grows only for a contract that warrants it. Raw CSS, tag, `data-slot` and Lucide selectors and per-file disables stay out. `navigation`, `toast`, `records`, `columnHeaders` and `cards` are shared, and computed styles are read with `evaluate` on a located element.

### Visual coverage

Chromium captures both themes at the touch width 390 and the mouse width 1440, and the compact density at 1440 in light mode. WebKit captures light mode at 390 and 1440.

The visuals cover authentication, the dashboard and top bar, cards, lists and no matches, the subscriber and comment filters, sheets and selection, Create, Edit with its aside and action bar, View, wizards, repeaters and relation managers, and also action modals, sheets, deletion, the command palette, toasts, errors and the collapsed sidebar.

Full-page windows are sized so that sticky bars settle, and the bars are captured on their own. `compactDensity` sets the shell's root as the panel does. `settle` waits for deferred props, scrolls the remaining skeletons into view and goes back to the top. Docs previews follow the [frame procedure](#renderer-checks-and-screenshots).

The seed's dates follow the day of the run, so time-dependent content is hidden with its geometry kept.

- `dated()` masks `<time>`, the monthly audience growth and this month's writer fees, and `visual.css` fixes the widths of times and makes date inputs' text transparent.
- For `compare_previous`, hide the figure (`dl:has(> dt + dd + dd) > dd:first-of-type > span:first-child`) and the comparison (`dd + dd`), keeping both one line tall, since their windows count from the request's time. The sparkline and the daily charts stay visible, since they count from the day of the run.
- Hide the **Published per week** drawing: its Monday buckets vary by weekday, and a mask leaves an edge visible behind a phone's bottom sheet.
- Hide the category labels with `visibility: hidden` through `data-halogen-chart-labels`, and the comments' date titles through `data-group-row`, as groups have no public hook.

Overlays are captured without the pages behind them, in UTC and en-US, with reduced motion and a CSP bypass for `visual.css`. `csp.spec.ts` checks the enforced policy.

Chromium's baselines live under `__screenshots__/{renderer}/` and WebKit's under `__screenshots__/{renderer}-webkit/`, shared by every engine and backend. Look at the expected, actual and diff images first. Only once a change of appearance is verified as intended, add the `update snapshots` label to the pull request: CI retakes the screenshots that differ in the image, with `--update-snapshots=changed`, and Halogen Bot commits the baselines to the branch and removes the label. Review each changed image against the feature in the commit. A refactor passes with the baselines unchanged, and no baseline comes from a developer's machine.

### Layout and accessibility

`reflow.spec.ts` walks every page the admin and the Vietnamese editor can reach, at all six widths, in light mode and both browsers. It checks the window's overflow, overlapping controls, tabs that don't hold their labels, unexplained clipping, the forms' alignment and the minimum targets of 24px for a mouse and 44px for a coarse pointer, allowing for intended ellipses, clamping and scrolling. The P72 detail tests measure computed styles at 1440px in both densities and at 390px with touch, in both themes for the comfortable density.

`accessibility.spec.ts` runs axe over each kind of page and overlay in both themes, in Chromium. It also checks non-text contrast, the mouse and touch target sizes and reduced motion. `focus-and-announcements.spec.ts` checks the focus through visits, saves, dialogs and deletes, in both browsers.

### Isolation and diagnostics

Scenarios run one after another on the deterministic seed. Each file opens with a comment on its coverage and its mutations. Data a scenario needs is in the seed, mutations use names unique to the run, assertions count the rows they observe, and changed seed records are restored. Staff's `logIn` reaches `/admin/forge`, tenancy scenarios switch to Anvil, and Vietnamese runs at `/login` and `/write/forge/drafts` with labels from `halogen/vi.json` or the portal's catalogs.

Import `test`, `expect`, login, finders, density and the `audit` helpers from `support.ts`. The `errors`, `run` and `renderer` fixtures track failures, unique names and the chosen renderer. A console exception or a Vite request fails the scenario unless a deliberate failure has an explicit matching pattern. WebKit can report a failed load after a visit cancels a request, which the helper allows on that page within one second.

`audit` refuses WCAG 2.2 A and AA violations at every impact level, target size included. A call site excludes a rule only where another check covers it, as the dashboard does with measured targets. Create pages through `browser.newContext`, so that axe can open another page, and scroll lazy charts, managers and View entries into view before waiting on them.

Read `test-results` beside the fixtures' output for the expected, actual and diff images, and run `npx playwright show-trace <trace.zip>` for a retained trace. On CI, a failed shard uploads `traces-<backend>-<engine>-<shard>`, and the run's `playwright-report` holds every shard's results.

## Finish the authorized lane

Stop only the processes you started. Never modify or serve `~/Workspaces/laravel-rust`, use port 8000 or write the `laravel` database. The maintainer's `--kill-others` group can end the app when a child dies. Use private test databases, and drop them and their numbered copies at the end.

Match each check to its behaviour: pure logic, compile-time bounds, shared HTTP answers, permitted and denied requests, invalid input and package rules with no place in The Forge, each at its layer. An owned resource gets its isolation, ownership and smoke coverage, and a shared opt-out is documented. Async work has its fake's assertion and its write origin checked, and pages their typed helpers. Parity declarations and both known-missing lists stay true.

A wire change needs the three contract suites. Review generated sources, snapshots, scenes and intended visuals together with their inputs, and rewrite the pages and maps a change affects whole. Docs need `docs_pages` and the Shop or docs crates' targets that hold the affected samples, Go pages Go Shop's tests and scene checks, and a preview change a reviewed generation, a clean rerun of the previews' crate and the renderer's previews test. Work on prose alone needs the documentation checks that cover it.

The suites run in CI, not on the maintainer's machine (D72): run the targeted checks of the files you change, such as `cargo fmt --all`, `gofmt -l .`, a workspace's `oxfmt` and `oxlint`, or one test, and let the pull request's `ci` run the rest. Label the pull request `e2e` when it changes what the browser suite covers, and `update snapshots` when its look changes on purpose. The nightly full matrix covers every engine, both browsers and each framework release.

Restore the copies that CI owns with `npm run copies:restore` after the last local check that needed them. The contract and its copies, generated types, the corpus, role snapshots, scenes and reviewed baselines are committed with the sources that need them.
