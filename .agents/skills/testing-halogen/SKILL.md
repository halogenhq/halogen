---
name: testing-halogen
description: Verify Halogen's Rust and Go packages and applications, the shared contract, HTTP cases, builder parity, renderer conformance, Shop samples and previews, Forge feature tests, Precognition, tenant isolation, async fakes and export failures. Use for CI checks, benchmark baselines, generated sources, browser scenarios in Chromium and WebKit on all four engines, accessibility, screenshots and local verification.
---

# Verifying Halogen

Start with the behavior a user can observe. Write a shared HTTP case for an answer both editions owe the user. Put a language-specific test beside the magazine feature that uses it. Reach for a [package fixture](#package-fixtures-for-panels-tenancy-and-extensions) when the behavior has no place in The Forge. Test pure logic in its package. Follow `AGENTS.md` for placement and [prepare the embedded files](#build-output) before testing changes to their sources.

Read the implementation alongside `docs/rust/testing/index.md` and the helper inventory in `docs/rust/testing/reference.md`. For `#[laravel::test]`, factories, `acting_as`, fakes, `app.job`, `app.callback` and `freeze_time`, load `testing-laravel-rust-apps`. For Go, read `writing-halogen-go-packages` and the resolved `go.laravel.com` module's `docs/testing.md` on `laraveltest.New`, `RefreshDatabase`, `SeedOnce`, `ActingAs` and `webtest`.

## Find the workspace

- Run Cargo in `rust/`. The workspace holds `Cargo.toml`, `Cargo.lock`, `halogen`, `halogen-schema`, `halogen-macros`, `halogen-react` and two apps, The Forge in `examples/demo` and Shop in `examples/shop`.
- Run Go commands in `go/` unless the command names another module. The Go 1.27 module `halogenhq.dev/halogen` holds the panel and builders, `schema` on `encoding/json/v2`, the `halogentest` kit and runners, `react` and `lang`. Shop, The Forge and its Redirects plugin have separate modules in `go/examples/shop`, `go/examples/demo` and `go/examples/demo/plugins/redirects`. Keep `go.work` local.
- Run npm at the repository root. `npm ci` installs the packages, The Forge, Redirects and the browser suite from one lock file. Use `--workspace <name>` for one package.

Both editions read `contract/v1` and the data under `conformance/`. That directory holds presence cases in `contract/v1`, the frozen schema corpus in `corpus/v1`, expression, field-state and wire-name cases in `vectors/`, builder cases in `parity/`, HTTP cases in `http/` and Playwright in `browser/`. Tests read shared files by relative path. Published packages embed their own copies of the contract, catalog and renderer bundle.

## Select the test layer

| What to verify | Where to look | Targeted checks |
|---|---|---|
| Pure logic | Rust `#[cfg(test)]` modules, including `tests.rs` in directory modules, and adjacent Go `_test.go` files | `cargo test -p <crate> --lib <name>` and `go test ./<package>` |
| Rejected programs | Both crates' `tests/ui/` trybuild fixtures and Go's joined panel boot errors | `cargo test -p halogen -p halogen-macros --test ui` and `go test ./...` |
| Generated Rust | Token tests for emitters in `rust/halogen-macros/src/resource/` | `cargo test -p halogen-macros --lib resource::` |
| Panel fixtures | `rust/halogen/tests/` and its shared `support/` | `cargo test -p halogen --test <file-stem>` |
| Renderer integration | Fixture and embedded renderers, custom page actions, dashboards and the Go root view | `cargo test -p halogen --test renderer --test custom_page_actions --test dashboards`, `cargo test -p halogen-react --test conforms`, `go test . ./react` |
| Contract and round trips | Schema, corpus, scene props and presence cases in all three suites | `npm test --workspace @halogenhq/conformance`, `cargo test -p halogen-schema --test contract`, `go test ./schema` |
| Generated wire types | Core regenerates `contract.gen.ts` and checks for drift | `npm run contract:types --workspace @halogenhq/core` and `npm run check` |
| Builder parity | Declarations against corpus files, plus frozen checksums and query rules | `cargo test -p halogen --test parity`, `go test ./halogentest/parity`, `cargo test -p halogen-schema` |
| Corpus and custom elements | `runCorpus` for every supported version and `runElements` for the element fixtures | `npm test --workspace @halogenhq/react -- corpus` |
| HTTP cases | Forge cases and Shop smoke cases in `conformance/http/` | `cargo test -p halogen-demo --test conformance`, `cargo test -p halogen-shop --test smoke`, `go test ./tests/conformance` in Go Forge and `go test ./tests/smoke` in Go Shop |
| Documentation structure | `rust/halogen/tests/docs.rs` checks the three sets of pages, their navigation, attachments and coverage links | `cargo test -p halogen --test docs` |
| Sample compilation | Shop's `src/docs/` and Go Shop's `docs/` packages | `cargo test -p halogen-shop --doc`, optionally filtered by `forms::TextInput`, and `go vet ./...` followed by `go test ./docs/...` in Go Shop |
| Preview scenes | Shop extraction, committed JSON, the React frame and Go's comparison with the same scene IDs | `cargo test -p halogen-shop --test docs_previews`, `npm test --workspace @halogenhq/react -- previews`, `go test ./tests/scenes` in Go Shop |
| Domain behavior | Each Forge's `tests/<area>` with an explicit `DATABASE_URL` for the engine under test | `cargo test -p halogen-demo` or add `--test posts`, and `go test ./...` or `go test ./tests/posts` in Go Forge |
| Frontend | Vitest in Node for core and jsdom for the renderer, plus each workspace's TypeScript checks and page-map proofs | `npm test` and `npm run types:check` |
| Static checks | Framework boundaries, unused dependencies, generated props, formatting, lint and Go analysis | `npm run check`, `cargo machete`, `go vet ./...`, `go tool -modfile=tools/go.mod golangci-lint run ./...` and `go tool -modfile=tools/go.mod govulncheck ./...` |
| Browser and database behavior | Both Forges on PostgreSQL, MySQL, MariaDB and SQLite, with Chromium and WebKit coverage as described under [Browser scenarios](#browser-scenarios) | `npx playwright test` in `conformance/browser` |

Build before `npm run check`. The bundle check reads `packages/react/dist/panel`. The root check runs neutrality, Knip and `props:check`, then each workspace's checks. `props:check` regenerates the demo, Redirects and Shop `.schema.d.ts` files with json2ts and rejects differences. Workspace checks cover formatting, lint, strings, absence of agent attributes and replaced libraries, registry files, values and browser selectors. They need neither Cargo nor Go. The root `types:check`, `test` and `build` run the matching workspace scripts.

Install cargo-machete with `cargo install cargo-machete --locked`. CI pins its version. The `[workspace.metadata.cargo-machete.renamed]` table in `rust/Cargo.toml` identifies `laravel` as the library of `laravel-rust`. Go records its tools in `go/tools/go.mod` and `go/tools/go.sum`. Update one with `go get -tool -modfile=tools/go.mod <module>@<version>`.

### Review generated output

Role snapshots live in `rust/examples/demo/tests/snapshots/<slug>.<role>.json` and in `testdata/snapshots/` beside the Go test. When a snapshot or a Rust Shop preview scene is missing or stale, its test writes the result and fails. Review the diff, rerun cleanly and commit the generated sources with the change. Go Shop reads the same scenes. Parity and HTTP runners never write expectations. Derive them from the contract and Halogen's rules.

For a wire change, edit `contract/v1`, update the Rust and Go types, then run these commands at the repository root before testing. Commit both contract copies and the generated `packages/core/src/contract.gen.ts` with the contract. The frontend job compares both copies with the original.

```shell
npm run contract:types --workspace @halogenhq/core
for copy in rust/halogen-schema/contract/v1 go/schema/contract/v1; do
    rm -rf "$copy" && cp -R contract/v1 "$copy"
done
```

Keep every released corpus checksum intact. Extend v1 with a separate file, append its checksum to `conformance/corpus/v1.sha256` and add its [parity case](#builder-parity). Examples include chart widgets, upload handling, filter forms and layouts, list items and modes, saved views, table pagination and queries, and resource names.

Review trybuild diagnostics on the minimum Rust leg's toolchain from `.github/workflows/tests.yml` with the committed `rust/Cargo.lock`. Use `TRYBUILD=overwrite` only there. Keep the compiler and framework wording, including when a move changes only a source path. Other legs set `HALOGEN_SKIP_COMPILE_FAIL=1`.

### Build output

Use the bundle and catalog built from the sources under test.

| Source | Rust copy | Go copy |
|---|---|---|
| `packages/react/dist/panel` | `rust/halogen-react/dist` | `go/react/dist` |
| `packages/core/lang/en.json` | `rust/halogen/resources/lang/en.json` | `go/lang/en.json` |

The fifth output is `rust/examples/demo/public/build`. It holds `halogen/theme.css` from `build:theme` and the asset module `halogen-extensions.js` with its `halogen/*.js` chunks from `build:halogen`. CI alone commits these five outputs. Leave them out of agent branches and pull requests.

#### Local tests

After `npm ci`, build core, the renderer and the demo frontend at the repository root. Start with empty output directories. Vite preserves the theme during the asset build and would also preserve obsolete chunks.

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

For a Go-only change with unchanged frontend sources, the committed Rust copies also work. Clear the destination so the files land directly in `dist`.

```shell
rm -rf go/react/dist
cp -R rust/halogen-react/dist go/react/dist
cp rust/halogen/resources/lang/en.json go/lang/en.json
```

Rebuild the Rust binary to embed the bundle or use `APP_DEBUG=true` to read from disk. `npm run watch --workspace @halogenhq/react` writes to `rust/halogen-react/dist`. Keep the outputs through feature and browser tests. As in `.claude/workflows/halogen-phase.js`, restore the copies and clean up added chunks just before committing.

```shell
git restore --source=HEAD --staged --worktree -- rust/halogen-react/dist rust/halogen/resources/lang/en.json rust/examples/demo/public/build go/react/dist go/lang/en.json
git clean -fdq -- rust/halogen-react/dist rust/examples/demo/public/build go/react/dist go/lang/en.json
```

#### What CI tests

Keep every required check in `tests`, `assets` and `bench` on the pull request's latest commit (D8). Job names must distinguish workflows and matrix legs, for example `bench frontend`, `demo on MySQL 8.4` and `e2e on SQLite`. Path filters can leave required checks pending.

The `frontend` jobs in `.github/workflows/tests.yml` and `.github/workflows/bench.yml` run `npm ci` and `npm run build`, copy the bundle and catalog to both backends, clear the demo build directory and build its theme and asset module. Downstream jobs replace committed outputs with the artifacts from that commit.

| Artifact | Contents | Consumers |
|---|---|---|
| `frontend-build` | Rust bundle and catalog plus the demo build | `rust`, `databases`, `plugin-template`, `skeleton`, `e2e`, `mcp-authorization-server` and `bench` |
| `go-copies` | Go bundle and catalog | `go`, `go-databases`, `go-plugin-template`, the Go legs of `e2e` and `go-bench` |

The tests workflow compares each copy with its source, including both contract copies. It sets `CARGO_PROFILE_DEV_DEBUG=line-tables-only` to keep locations in backtraces and reduce linker memory and disk use.

- `rust` tests the minimum, latest release and `0.x` branch of laravel-rust. `databases` runs Forge feature tests on PostgreSQL 15 and 19, MySQL 8.4 and 9.7, MariaDB 10.11 and 12.3, and SQLite. With `--no-fail-fast` other binaries finish after one fails. Read the final list of failed targets.
- `go` needs no Node. For the minimum in `go/go.mod`, latest tag and `0.x` branch of Laravel for Go it selects the same dependency across modules. It runs vet, golangci-lint, govulncheck and tests on Halogen, then vet and tests on Shop, The Forge and Redirects with SQLite and tests with separate PostgreSQL 18 databases. `go-databases` covers the other PostgreSQL releases and the MySQL and MariaDB matrix above on each framework leg.
- `plugin-template` and `go-plugin-template` generate plugins with a migration and an element from the corresponding Shop console. They test outside the host on SQLite. Check Rust package contents and Go formatting and vet too.
- `e2e` runs both Forges on PostgreSQL 18, MySQL 8.4, MariaDB 11.8 and SQLite. The arm64 runners install Chromium's headless shell. The matching Linux image supplies both browsers for screenshots and WebKit for layout checks. Each engine uses the same baselines. Failed legs upload `e2e-traces-<n>` with the zero-based matrix index.
- `assets` runs `npm audit`, builds before `npm run check`, then runs `npm run types:check`, `npm test` and size-limit. The copy comparisons belong to `tests`.

The benchmark workflow runs on every pull request, push to `main` and manual dispatch. At 10,000 and 1,000,000 rows the Rust benchmark covers the four browser matrix engines and uploads `bench-<engine>` JSON. The Go benchmark covers PostgreSQL 18 and SQLite.

For a pull request, `.github/scripts/bench-baseline.sh` searches the last 50 completed `main` runs for the latest complete report from a push or dispatch where that engine's job passed. It checks the engine, bundle, row counts, cases and failures before setting `BENCH_BASELINE`. A missing baseline fails the leg unless `bench-without-baseline` allows the initial report for an engine. The `accept-bench-regression` label allows an intentional regression. The next qualifying report on `main` supplies the baseline.

#### What CI commits

On pushes to `main`, `.github/workflows/build.yml` watches `contract/**`, `packages/core/**`, `packages/react/**`, `package.json`, `package-lock.json`, `.node-version`, `rust/Cargo.toml`, `rust/Cargo.lock`, the four Rust crates, `rust/examples/demo/**` and the workflow itself. Rust inputs matter even when the frontend stays identical.

The `halogen-bot` GitHub App checks out the latest `main`. The job builds and checks the bundle, catalog and contract copies and builds the theme and asset module in an empty `public/build`. If the five outputs change, `halogen-bot[bot]` commits and pushes with the app token and `[skip ci]` to avoid another run.

A successful build on `main` triggers deployment to [demo.halogenhq.dev](https://demo.halogenhq.dev) through `.github/workflows/demo.yml`, even without an output commit. Other results skip deployment. Both workflows accept manual runs on `main`. The [documentation site](https://halogenhq.dev) deploys manually outside this repository.

### Design tokens

Run `packages/core/src/tokens.test.ts` in Node for both themes, both densities and coarse pointers (D45). Text needs 4.5:1 contrast. Control boundaries, rings, strong borders, selected fills and chart marks need 3:1 after blending opacity. Decorative borders have no minimum. Check that compact sizes shrink consistently while mouse targets reach 24px and coarse targets reach 44px.

The tests also cover 16, 24 and 32px page padding, a 14rem column minimum, a 320px aside, 1280px content, top bar offsets and layer order. Fix the token when an assertion fails.

## The contract

Follow `contract/README.md`. Run all three offline suites against the same corpus, scene props and presence cases.

- `packages/conformance/src/contract.test.ts` compiles every v1 file in strict mode with Ajv 8's `ajv/dist/2020` and `ajv-formats`.
- `rust/halogen-schema/tests/contract.rs` registers the embedded `halogen_schema::contract` files with `jsonschema`. It validates each document and round-trips it through the Rust type. A scene prop needs a corresponding page prop and passes through that page's props type. Failures identify dropped, added and changed JSON pointers.
- `go/schema/contract_test.go` validates with `halogentest.Validate` and round-trips with `encoding/json/v2`. The kit registers `schema.Contract()` under `schema.ContractBase` with santhosh-tekuri/jsonschema and no external loader. `halogentest.CorpusParts` associates each part with its definition. It takes the paginator without the list's records and merges query settings over an unfiltered first page with no search or group.

In `go/halogentest/contract.go`, `loadContract` uses `sync.OnceValues` per test binary and compiles each definition on first use. Account for this cost when timing the first test.

A presence file supplies a `ref`, a valid `document` and `cases` for `absent`, `null` and `value`. Cover page and shared props and nested definitions such as `Panel` and `OptionForm`. Rust uses `Option<Option<T>>` with `serde_with`'s `double_option`. Go uses `schema.Nullable[T]` with `omitzero`. An omitted field stays absent and an explicit null survives serialization.

When a field gains a state, add its cases and any missing definition file, change both types and register the definition in Rust's `presence_round_trip` and Go's `presenceReader`. An unrecognized definition fails the suite. Go uses tagged `BuiltinComponent` and `BuiltinColumn` for typed built-ins. The open `Component` and `Column` in forms, infolists and tables preserve arbitrary JSON props.

## Builder parity

Map each frozen file in `conformance/parity/cases.json` to a declaration built in each language. Compare against the file and report the first differing JSON pointer. An intentional difference belongs in the case's `rust` or `go` field, with a `replace` map of JSON pointers and a `note` explaining why.

- In `rust/halogen/tests/parity/`, `main.rs` runs the cases and `every_case_is_built_or_known_missing` checks coverage. `declarations.rs` maps each ID to a function using the real builders and fixture models.
- In `go/halogentest/parity/`, register a `func(t testing.TB) []any` by ID in `halogentest.Declarations`. `halogentest.ReadParity(t, "../../../conformance")` reads the shared data. `AssertCoverage` checks the mapping and `AssertBuilds` compares and validates each part against the contract.

Each case needs exactly one implementation or a `conformance/parity/known-missing.json` entry for each language. The entry needs `language`, `declaration` and `phase`. Remove it when the declaration lands. Reject declarations with no case and corpus files without a mapping. A builder failure against a released case calls for investigating the builder. Preserve the frozen file.

## HTTP cases

Write expected values first. The format in `conformance/http/case.schema.json` adapts Filament's cases. Put `<area>/<case>.json` under `conformance/http/`. The two Forges run the cases outside `smoke/`, including accounts, actions, activity log, API, authentication, discussions, editable columns, exports, global search, imports, lists, nested resources, notifications, pages, Precognition, protected state, realtime, relation managers, resources, security, tenancy, uploads, visits, widgets and writes. Both Shops run `smoke/`.

Give a case a `description`, an optional `persona` from the seed's `Role` and ordered `steps`. Omit the persona for a guest. Each step pairs a `request` with its expected `response`.

- Send `method` and `path`. Supply `query`, `headers`, `from`, a step-specific `persona`, `json` or `form` and uploads in `files` as needed. Inertia supports `inertia`, `version`, `partial` with `component` and `only` or `except`, and `followRedirects`.
- Expect `status`, then any relevant headers, redirect path or URL, JSON body, component, props, flash and errors. A null header means absent. `"$any"` matches a present value. `"$etc": true` permits additional object keys. Other values match exactly. Document deliberate differences with the response's `rust` or `go` pointer replacements and required note.

Runners keep cookies per persona and use the last page's asset version unless the step overrides it. Start with a full page before an Inertia GET or a redirect-following Inertia request. Without a version the runner rejects the visit to avoid a 409. Each page goes through contract checks for full or partial props, flash and errors. Failures identify the case, step and differences.

Rust's `halogen::testing::HttpCases::read(directory)` validates the format with `contract-checks` enabled. Select `case(name)` and call `assert_passes(&app, act_as)`. The callback authenticates each request for the selected role. `rust/examples/demo/tests/conformance.rs` uses `seed_once(app::seeders::database)`, a fixed `APP_KEY` for encrypted seed data, and the first seeded member in each role. `every_case_runs` catches missing tests. Rust Shop's runner is `rust/examples/shop/tests/smoke.rs`.

Go's `halogentest.ReadHTTPCases(t, directory)` validates the format. Use `Names()` and `Case(t, name).Run(t, client, actAs)` with a `*laraveltest.Client`. Each persona has a separate `NewBrowser()` on `APP_URL`'s origin. `halogentest.ActAsFirst[models.User](t, ctx, "role")` selects the first seeded member. The runner reads the `data-page` script on a full visit and JSON on an Inertia visit.

In `go/examples/demo/tests/conformance`, `RunEach(t, names, missing, open)` obtains a seeded `tests.New` client and `ActAs` per subtest with the same fixed key as Rust. `ReadKnownMissing` reads `known-missing.json` beside the runner. A listed failure skips with its phase. A listed pass or an unknown case name fails the run. Remove passing entries in the same change. Go Shop's `go/examples/shop/tests/smoke` runs each smoke case with `RefreshDatabase` and `SeedOnce`.

## Renderer contracts and conformance

Run `halogen::testing::assert_renderer_conforms::<R>()` in a renderer crate. `rust/halogen-react/tests/conforms.rs` exercises the real React bundle. Check the following together.

- The ID is a plain name and the schema matches `schema::VERSION`.
- The bundle contains `app.js`, `app.css`, `fonts.css` and a parseable Vite manifest. Every shared entry, Halogen's and the renderer's, has both a manifest entry and a file.
- Each page in `PageComponent::ALL` maps to an existing file under the manifest key derived from `Renderer::PAGES` and `EXTENSION`. A moved page can leave a missing key such as `src/pages/Resources/Index.tsx` and break the root view's preloads.
- Each required stub exists and the stylesheet belongs to the renderer's npm package.

Use the static renderer in `rust/halogen/tests/support/renderer/` for neutral panel tests. Keep its empty modules, shared entries, manifest, stylesheet and stubs aligned with the contract. Go's `halogentest.NewFixtureRenderer()` serves the equivalent under `/vendor/halogen-fixture/`. Register it as a renderer package as in `go/views_test.go` and `go/locale_test.go`. Both fixtures are for tests only.

`go/react/react_test.go` runs `halogentest.AssertRendererConforms(t, react.New())`, checks stubs against Rust and serves the embedded bundle under `/vendor/halogen-react/` without Node. Check compression, immutable hashed chunks without `?id=`, the package stylesheet, preloads from the entry and first page, and manifest entries for the import map's Halogen and renderer modules.

Bind `runCorpus` and `runElements` from `@halogenhq/conformance` to the renderer's mount functions. `packages/react/src/corpus.test.tsx` uses `scenePage` and `SceneView` for forms, infolists, lists, relation tables, widgets, render hooks and custom page actions. Testing Library drives DOM events. Console errors and WCAG 2.2 A and AA axe violations fail the suites.

Use role, label and text queries. Reserve `data-halogen` hooks and whole-text assertions for the hook's own contract, such as chart labels. The corpus restricts query kinds, covers supported schema versions and N-1 behavior and checks Lucide against `LUCIDE_VERSION`. The element suite covers naming, properties, change, blur, live state, column and entry values, widget and hook props, page layout and header actions. Cover shell, tenant and navigation props separately in the renderer or browser.

In jsdom disable `ResizeObserver` only for corpus chart scenes so charts use their initial size. Table widgets need it to observe scroll edges. In cold and warm runs wait for suspended client tables, lazy controls, layouts, actions, entries and table parts before querying synchronously.

Keep renderer-specific behavior in renderer Vitest tests. The neutral crates, Go outside `go/react` and `go/examples`, core and the conformance package exclude the words `react`, `tsx`, `jsx`, `vue` and `svelte` and their framework adapters, including in fixture names, messages and manifests. Keep the root neutrality checks intact.

## Shop samples and docs previews

Load `writing-halogen-docs` and its Shop reference for page structure, domain data and sample conventions. Rust Shop's `app` library attaches `docs/rust/` pages through `rust/examples/shop/src/docs/`. Its `readmes.rs` attaches `README.md` and `rust/halogen/README.md`. The Forge supplies domain tests. Shared pages have no Rust or Go samples, Shop attachments or previews.

Use `rust,standalone_crate` with hidden `# use app::*;` and a hidden main for item-only samples. Use `rust,no_run,test_harness` with `app` imports for tests. A plain `#[model]` supplies the columns builders need. Back `rust,ignore` for unbuilt APIs with an unfinished roadmap phase. Historic upgrade guides follow the docs skill's separate rule.

`rust/halogen/tests/docs.rs` checks front matter, nonempty content, prose including titles, descriptions and preview text, navigation, links, anchors, fences, coverage links, attachments and scenes. The outline and sidebars must match the pages. Each Rust page needs a Go counterpart with the same ordered H2 and H3 anchors, a permitted Rust-only mark or a phased entry in `docs/go/known-missing.json`. Go includes must resolve to Shop regions. Shared pages exclude server code. Shop doctests compile samples. Append `-- --list` to the doctest command to check collection by line.

Put `{preview="<alt>"}` after the language and Rust attributes. Only `title` and `preview` may share the braces, once each. Avoid double quotes and backslashes inside values, including escapes, which can silently lose a doctest. Previews require nonempty alt text, a compiled standalone sample and a committed scene. Keep them off `compile_fail` blocks and out of front matter.

### Go Shop's samples and scenes

Go Shop's samples live in packages under `go/examples/shop/docs/<section>/<page>/`, including `admin` and `tests`. Mark each region with `//#region <section>/<page>/<n>` and `//#endregion` using the corresponding Rust fence's ID. Run `go vet ./...` and `go test ./...` in Go Shop to compile samples, exercise tests and run smoke cases.

`tests/scenes/scenes_test.go` compares Go declarations with the shared JSON in `rust/examples/shop/previews/`.

| Map | Comparison |
|---|---|
| `scenes` | `TestEachPreviewedSampleDrawsItsRustScene` compares the form, table, infolist or record actions on the sample resource. |
| `pageScenes` | `TestEachPreviewedPageDrawsItsRustScene` boots the resource with the renderer and seed, visits the mapped URL as admin and compares resource and header actions. |
| `inputScenes` | `TestEachPreviewedInputSampleDrawsItsRustFields` compares input fields. |
| `widgetScenes` | `TestEachPreviewedWidgetDrawsItsRustScene` compares widget content. |
| `toastScenes` | `TestEachPreviewedNotificationDrawsItsRustToast` compares the notification toast. |

`TestEachRegionWithARustSceneHasOne` detects a region with a Rust scene and no mapping. Record an unsupported difference with its phase. Preserve the sample's intent.

### Extraction and scene generation

`rust/examples/shop/build.rs` parses the Rust pages with pulldown-cmark. It numbers every fence from 1, so `forms/text-input/3` names the third fence even when earlier fences lack previews. Moving a fence can require moving Go regions and regenerating scenes. Extraction restores rustdoc's hidden lines (`# `, a lone `#` and escaped `##`). The build uses syn to write modules under `OUT_DIR`. `rust/examples/shop/tests/docs_previews.rs` includes them and calls each builder.

| Section | Sample and record selection |
|---|---|
| Forms and layouts | A resource form, free form builder or component expression in main. Edit shows the first sample after `format_states`. A local `Input` starts on an empty Create form. |
| Tables | Any resource, free table builder or column expression. Show all sample records unless illustrating an empty state. |
| Infolists | A resource infolist, free builder or entry expression. Show the first record with repeatable View states. |
| Actions | Open the first `Action<R>` or `ResourceAction<R>` modal or confirmation through the runner. Use the last sample record, an open order for order actions, or the list header for resource actions. |
| Widgets | A free function returns database-free stats, stat arrays, a stats overview or chart content, including supported `Result` wrappers. |
| Resources | Use the resource's infolist, header builders and page to select View, Edit, Create or Index. View uses the first record and Edit the last. |
| Notifications | Extract the first notification builder before `send`, `send_to_database` or `broadcast`. Serialize the toast without delivery. Literals and supported string, integer and boolean parameters work. Computed locals, records, users and `self` have no supplied value. |

A free builder's return type identifies the model. Expressions use the first `Model::column` path. Free table and infolist builders and column and entry expressions get a generated resource with the Shop policy so relations resolve.

`Sample` supplies seed-derived records, loaded options and relationship labels by path. Include nested values such as `items.product_id` and `page.product.product_id`. Repeatable entries wrap items as `{ "values": …, "urls": {} }`. For lists, `list_state` applies sort levels, grouping, filters and requested tab badges. `chosen_query` can illustrate a user sort or group. Use stable key tiebreaks, explicit date groups, query-filter and tab predicates. The frame needs the resulting groups and counts in props because it makes no database queries or server visits.

Run `cargo test -p halogen-shop --test docs_previews`. The test compares semantic JSON, writes changed or missing scenes, removes obsolete ones and fails on drift. Its `missing` check walks named fields, columns and entries through layouts against top-level keys on Edit, View or the first list row. Inspect nested containers and later rows yourself. Create forms, empty lists, action inputs, widgets and toasts skip the value check.

Fix missing values in `Sample`. Review generated and deleted scenes, rerun cleanly and commit scenes with their pages. Serialization cannot demonstrate callbacks or interaction. Record-dependent `computed`, `default_with` and `icon_with` closures don't run. An Edit record hides Create defaults. Expressions need their input fields. Omit a marker when the option can't appear, or rewrite the page around a sample where it can.

### Renderer checks and screenshots

Run `npm test --workspace @halogenhq/react -- previews`. `packages/react/src/previews.test.tsx` eagerly loads the committed JSON, requires scenes and mounts each with `scenePage` and `SceneView` from `packages/react/preview/scene.tsx`. Wait for lazy content and nonempty body text. A lone icon supplies no text. Reject unknown components and console errors. Widget previews disable `ResizeObserver` to give charts an initial size in jsdom.

Share `preview/client.ts` between the tests and frame. It serves select options from scene data and an `actionModal` partial reload from record action footers. Check buttons and fields in the open dialog, including restock. Unsupported requests must fail offline.

Toast tests stub `scrollHeight`, `offsetHeight` and a `ResizeObserver` that reports on observation and demand. Size the scene to its content during entry and after changes such as font loading or narrowing. Tests of `atRest` in `preview/rest.ts` stub animation frames, fonts, `getAnimations` and loading counts. Wait through successive loads, fonts and finite animations, ignoring endless spinners. A mock of `@/lib/toast` delays `toast()` to simulate icon and action code. `src/components/suspense.test.tsx` checks that loading lasts from fallback to content.

Build with `npm run build:preview --workspace @halogenhq/react -- --outDir <folder>`. From `packages/react` serve it with `npx vite preview --config vite.preview.config.ts --outDir <folder>` on a free port. Inspect `?scene=<section>/<page>/<n>` in both appearances at 286px below `md`, 433px up to `xl` and 661px from `xl`. The widest column is 898px.

Wait for `{ halogenPreview: { ready: true } }` through a window `message` listener. A standalone frame is its own parent. The first render must commit and paint with no pending content, fonts or finite animations. Suspense fallbacks, placeholder icons, delayed toast code and toast entry all count. Size the viewport to the reported document height and remeasure after width changes. Tall viewports displace fixed dialogs and toasts. Action and notification scenes reserve the overlay or stack height and clear the shell's minimum height.

A height change after readiness without input breaks the site's reserved space. Use Playwright's `page.route` to delay chunks such as `notification-actions-*.js` and fonts such as `*.woff2`. Record messages and verify the scene is drawn at readiness and stays the same height.

Compare alt text with actual labels, values, icons, colors, disabled states, density and nesting. Toast previews persist at bottom end and can't illustrate expiry. Options requiring a 48rem or 56rem container or the `md` viewport don't fit the three posters. Leave them unmarked. Use the docs skill for authoring and the frontend skill for frame behavior.

## Package fixtures for panels, tenancy and extensions

Use `rust/halogen/tests/support/` for crate integration tests. Import it with `pub mod support;`. The test crate supplies its panel and any local stores or trait implementations. Halogen leaves driver selection to the host. Its dev-dependencies enable PostgreSQL for tests.

- `support/mod.rs` defines one `User` with `id`, `name`, `is_editor`, `reads_metrics`, `reads_reports` and `works_for_anvil`. `EDITOR` is Ann, with both read flags. `WRITER` is Bao, with all flags clear. The user implements `Authenticatable`. The `Users` session provider finds nobody, so send signed-in requests with `acting_as`.
- `support::create(panel)` builds the application. Use `support::configure(panel)` to add services, another panel or other configuration before `.create()`. It follows `plugin_app`'s setup with a local user so tests can implement notification and impersonation traits. `Write` identifies the second panel. `boot_report` returns the panic text for an expected boot failure.
- `support/tenants.rs` defines `Publication`, `FORGE` and `ANVIL`. Publications resolve by slug and implement `RouteModel`, `RouteParam`, `HasKey` and `Tenant`. The user's `HasTenants<Publication>` always includes The Forge. `works_for_anvil` adds The Anvil. `PUBLISHER` is the editor with both memberships.
- `support/renderer/mod.rs` defines `renderer::Fixture` over a static bundle. The directories `support/elements/`, `support/openapi/` and `support/themes/` hold inputs for the corresponding tests.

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

Choose `app.halogen().tenant(&FORGE)` or an explicit URL. For the second panel select `panel::<Write>()` before the tenant. Inertia visits need `X-Inertia` and the asset version from `page().version` to avoid a 409. Use `submitted_from` for page-returning writes and accept `application/json` for JSON. Carry cookies through redirects to a Halogen page before checking flashed toasts with `assert_notified`.

`StoredRecords` looks past scopes at the underlying records. Halogen implements `HasKey` for Laravel models and `StoredRecords` for serializable models, reading the model's table on its connection. Fixture rows can supply `HasKey` and implement `StoredRecords` when a test needs unscoped reads, as the pitch store does.

Extension crates can test without a host. Check a plugin with `assert_plugin_conforms::<U, P, R>()` or `assert_plugin_conforms_in::<P, R, _, _>(panel)` for a specific panel. Build feature tests with `plugin_app(base_path, panel)`, `FixtureUser` and `sqlite::memory:`. A theme uses `assert_theme_conforms::<T, R>()`.

## Domain tests in The Forge

Choose a magazine record and the area that owns its behavior. Keep persona, login, layout, coverage and first-use inventories in each Forge README aligned with the tests. Consult `halogen-components` for placement. Reserve test-local resources for misuse, hostile configurations, races and security opt-outs. Keep pure `TableSource` logic in `rust/halogen/src/table/source.rs`.

Rust has one test crate per area in `rust/examples/demo/tests/`, with `main.rs`, topic files and shared support. Go has packages under `go/examples/demo/tests/` using `tests.New`. Both cover activity, audience, comments, events, media, pages, panel, portal, posts, smoke, staff, taxonomy and tenancy. Go also has actions, console, domains, fields, plugins, security and stores. Each Forge has a conformance runner.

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

Run `assert_resource_smoke` for allowed roles and assert denials for the others. Go uses `halogentest.AssertResourceSmoke` in `tests/smoke`. Add resources and helpers to the smoke coverage and README maps. `install.rs` exercises the installer and generators on fixtures, including renderer, theme and panel generation. Redirects checks its custom-element notice with `assert_plugin_conforms` across renderers.

Rust areas include `#[path = "../support/mod.rs"] mod support;`. Support supplies `forge`, `anvil`, verified staff, the `Masthead` role matrix, `ActingAsStaff` on requests, form actions and state, challenge helpers, `draft`, `pending_comment`, `new_post`, query listeners and failing notification storage.

### Context and deterministic records

Staff use `tenant(&forge)` for `/admin/forge`. Login, MFA, confirmation and ending impersonation stay under `/admin`. Admins reach every title. Other users need membership. Give owned records an explicit publication or recycle it across nested factories. Otherwise a factory may create a different title and leave the expected list empty. Scope Go slug lookups to a title too. Both titles can have the same section or tag slug and PostgreSQL doesn't guarantee row order.

Use `app.halogen::<User>().tenant(&forge).scope(async || …)` outside requests for direct resource methods, resource, page and action URLs and `QueuedImport::store`. The `export_rows`, `export_rows_with` and `import_row` helpers enter the test panel's context. `Workplace` restores panel, tenant and write origin for jobs, callbacks and workflow steps. Use `app.job`, `app.callback`, `run_import_workflow` and `deliver_discussion_notification` without another scope. Host jobs inherit hidden context.

Admin smoke tests recycle records under the default tenant and panic without one. Test isolation against a foreign row with `assert_tenant_isolation` and creates with forged ownership or foreign related IDs with `assert_tenant_owns`. Exercise rows hidden by default by clearing filters and checking tabs. Explain shared resources such as staff, meetups, venues, agenda items and redirects in the coverage map. Keep saved views and widget caches tenant-specific. Portal tests use `panel::<Write>().tenant(&forge)`, Vietnamese and `acting_as` without MFA. Exercise shared actions in both panels and refuse runs outside their registration.

Set `DATABASE_URL` explicitly. Rust defaults to PostgreSQL. Use `--no-default-features --features mysql` with `mysql://` or `mariadb://` and `--no-default-features --features sqlite` with a private file URL ending in `?mode=rwc`. With laravel-rust 0.3.0 (U31), `refresh_database` leaves the named database alone. Server tests need permission to create test databases. Parallel SQLite tests use numbered copies beside the file. Go's `RefreshDatabase` uses numbered server copies and gives each client its own database for `sqlite::memory:`.

The posts' full-text tests skip MySQL and MariaDB because InnoDB indexes committed rows and the tests run inside transactions (U49). Check NULL-last ordering, accent and case folding on those engines, SQLite's ASCII case folding (D41), date buckets, grouping, cursors and saved views. Use explicit searched emails to avoid accidental factory matches.

Freeze time for windowed throttles. The upload limit test sends 61 requests within one minute against a limit of 60. Set both the panel and viewer zones. The Forge defaults to `Asia/Ho_Chi_Minh` and the date-group tests exercise Hanoi and Berlin.

### Requests and assertions

Start with typed requests such as `tenant(&forge).index::<PostResource>()`, `FormData` with `.set(Post::title, …)` and `call_page_action::<SettingsPage, PurgeCache>(())`. Use `in_cluster::<C>()` for a resource or page registered in a cluster. Check status, message, component and URL before props. A missing prop can mean an error page, and a 404 can mean missing membership or another title's record. The framework's `assert_inertia().component` looks for host files under `resources/js/pages`. Use the Halogen page assertions for panels.

- Pass original JSON versions to `versions`. A cell sends that value directly and an action converts it to text. Use `column_options` to search a relationship cell.
- Use `sort`, `filter`, `sort_relationship` and `filter_relationship` for typed queries, `filter_named` for renamed or query filters and `sort_computed` for computed columns. Use query pairs for multi-sort, groups, tabs, column searches and cursors. Encode nested constraint, operator, value and `.inverse` keys for custom and query-builder filters. Key Or positions as objects so arrays don't collapse to `[]`. Assert scroll and merge metadata for cursors and all records for client tables. Exercise bulk matching with all matches and with excluded keys.
- Give `save_view` a `SavedViewChoice` with the name, default, sharing and layout. Give `update_view` the ID and `SavedViewChanges`, and `delete_view` the ID. Check redirects to the list and 404 for changes to someone else's view.
- Exercise form, filter and page options under the right tenant. For live state, set typed fields, include the Edit record and check `assert_set` and `assert_not_set`.
- On writes that support Precognition use `precognitive()` or `precognitive_only(columns)` for `Precognition-Validate-Only`. Expect authorization and validation with no write. `assert_precognition_valid()` checks 204 and `Precognition-Success: true`. `assert_precognition_invalid(fields)` checks 422 and field errors. Shared answers live in `conformance/http/precognition/`.
- Post staff multipart uploads to `/admin/forge/uploads` accepting JSON. Supply the resource and field, optional record and action, or the page including its record path when applicable. Fake images and local or public storage, carry cookies and save the returned tokens, including nested paths. Pending uploads live in `halogen-tmp`.
- Export helpers select columns, format and keys. Import helpers accept text, bytes or workbooks with mappings. Row helpers test transformations without files or queues. Use `submitted_from` for redirected error bags and JSON for 422 validation errors. Base denials on role, membership and record.

Use `assert_halogen` for a full visit and `assert_halogen_partial_reload` for a partial response requested directly. This includes relation manager `reload(version)` and hand-built default view, widget, dashboard and View reloads. Send `X-Inertia`, `X-Inertia-Version`, `X-Inertia-Partial-Component` and `X-Inertia-Partial-Data`. For a `lazy_loaded` table call `load_table().await` before checking records. It merges deferred records into the page or leaves loaded records alone.

Both assertions decode known `PageComponent` props and reject unknown fields. The Forge and Shop enable `contract-checks` in dev-dependencies and `halogen:install` writes it for hosts. The feature checks complete props against their definition (`HostPageProps` for host pages), partial props individually, validation errors, flash and the JSON read by global search and form-state helpers. `reload_only`, `load_table` and `widget_data` validate merged props according to the original read. Failures identify the test, page, read mode, JSON pointer and rule. Missing shared props often mean a partial response was read as full. Reserve unchecked partial pages for kit unit tests.

In `rust/halogen/src/testing/page/`, `mod.rs` holds shared assertions. The other files cover tables, forms, entries, actions, render hooks, toasts and widgets. Prefer typed resource assertions, visibility, disabled, label and halt checks, widget data, `saved_views`, `saved_view` and `assert_saved_view_missing`. Use `equals`, `has_count` and `missing` for custom, shared, query, group, filter and scroll props without a typed helper. Role snapshots pin the form and table.

Go's `halogentest` checks the pages, partial reloads, flash and JSON it reads without a feature flag. Start with `halogentest.ResourceAt("/admin/forge/posts")`. `Store` and `Update` send JSON. `FormState` and `FormAction(name, state)` build requests for `Send`. Use `SubmittedFrom(t, page)` for Inertia submissions and `FormPage.AssertHasFormErrors` on the resulting page.

Use `ReadFormPage` with `AssertFormFieldExists`, `AssertFormFieldHidden`, `AssertFormFieldDisabled` and `AssertFormFieldReadOnly`. Use `ReadRelationManager` for a manager table, `CallAction`, `CallBulkAction` and `CallResourceAction` for runs, and `AssertNotified` for flashed toasts. `AssertCustomProps(t, component, schema, props...)` checks custom field, column, entry or render hook props against `<name>.schema.json`.

### Asynchronous work

Ship each async feature with a fake-based assertion (D35). Cover write and security events, database and broadcast notifications, record broadcasts, queued actions and bulk batches, relation manager runs (`queued_relation_manager_run`), exports, workflow and stepwise imports, discussion notifications and mail. Check activity presence and absence under the originating panel. Go's `AssertWriteEvent`, `AssertSecurityEvent` and `AssertActionEvent` in `halogentest` use the `eventtest` fake.

Exercise the real synchronous queue too. An import runs its workflow, batch and chunks inline. `rust/halogen-macros/src/import.rs` starts the workflow in `laravel::task::spawn` and awaits the task and its result to keep HTTP frames off the workflow stack without losing completion or errors.

Keep large generated store, update, batch, chunk and row write futures behind `macro_support::boxed`. Resolve resource slugs once when registering listeners as Redirects does. Inspect overflows in lldb. Lowering `RUST_MIN_STACK` can measure depth against the default 2 MiB. Raising it masks failures. U64 tracks framework task isolation.

An export queues a plan. Before reading keys in list order it rechecks panel access, tenant membership, `view_any` and `export`. It freezes keys on the files disk in ranges of at most 10,000 (`halogen::export::RANGE_ROWS`), then queues one batch job per range and a callback. `halogen::export::PLAN_TIMEOUT` is 30 minutes. On permanent denial, timeout or storage failure, `failed` sends the initiator an **Export failed** database notification and removes frozen ranges. A failed batch sends the same notification.

With `queue::fake`, pass `queue.queued_export_plan::<R, _>()` to `app.job` before looking for the batch with `assert_export_queued` or `queued_export`. Run jobs and callbacks from `queued_export` and `queued_run` through `app.job` and `app.callback`, changing access or records between steps. On the sync queue inspect the file and notification after the request.

See `rust/examples/demo/tests/posts/export.rs` and `rust/examples/demo/tests/audience/export.rs`. Moving a moderator to the editors' desk before planning must fail the plan with no batch or written keys. Permanent failure must send **Export failed** and delete frozen keys.

Use typed `global_search` assertions by role. `acting_as` supplies the user. Use `acting_as_staff` or `with_multi_factor_challenge_passed` for a session that has passed MFA. To exercise the challenge, freeze time and use `app_authentication_code` or the mail fake's `email_authentication_code`.

## Browser scenarios

Run Playwright in `conformance/browser/`. Read the Forge README for setup and [build the frontend](#build-output) when its inputs change. `backend.ts` selects the application directory, console binary, catalogs and excluded scenarios by `HALOGEN_BACKEND`.

- For `rust` (default), run `cargo build -p halogen-demo` in `rust/`, adding the engine flags from [Context and deterministic records](#context-and-deterministic-records). The console lives under `rust/target/debug` or `CARGO_TARGET_DIR/debug`. Use a SQLite file with `?mode=rwc&journal_mode=wal`.
- For `go`, run `go build` in `go/examples/demo`. The `demo` binary serves all four engines. CI uses a plain SQLite file URL for Go. The backend excludes AI access, OAuth consent and the profile's AI card scenario.

Set `APP_KEY` for the app, an explicit private `DATABASE_URL` and a free `E2E_PORT` from 8001 upward. A missing key can return 400. Without the database variable the config refuses to start a server because `migrate:fresh --seed --force` empties the database. It starts Reverb at `REVERB_PORT` or 2000 ports above the app, runs a sync queue without Node on `PATH` and logs emailed links to `SERVER_LOG`. Use `BASE_URL` for an existing freshly seeded server with its own Reverb and matching log.

Start Docker. Each renderer takes a successive app port and has four projects named by renderer ID. The config starts `run-server` 1000 ports above the base port in the Linux image matching the installed Playwright version. Apple silicon and CI use its arm64 build for the baselines.

1. Run `visual.spec.ts` in the image's Chromium on the untouched seed.
2. Run the same visuals in the image's WebKit.
3. Run the other scenarios in local Chromium.
4. Run `reflow.spec.ts`, `accessibility.spec.ts` and `joined-controls.spec.ts` in the image's WebKit.

Use `--project=react` to select all React projects without consuming subsequent file arguments. Add `visual.spec.ts` for both browsers' visuals. Tag renderer-specific cases `@react` and exclude foreign tags. Use the renderer fixture for vendor paths. Untagged behavior, axe, public hooks and custom elements apply across renderers.

Keep the same expectations across engines and browsers. Accept engine-defined collation differences as `posts-table.spec.ts` does for alphabetical order. Branch on `browserName` for different browser steps. For example, the toast scene grants WebKit only `clipboard-read` because the click writes without `clipboard-write`. With `isMobile` and `hasTouch`, enforce the same 44px coarse-pointer targets.

Prefer `getByRole`, `getByLabel` and `getByText`. Use `data-halogen` selectors only for a hook's contract. The browser oxlint config enforces `no-raw-locators` with a public-hook allowlist. Extend it only for a warranted contract. Avoid raw CSS, tag, `data-slot` and Lucide selectors and per-file disables. Share `navigation`, `toast`, `records`, `columnHeaders` and `cards`. Read computed styles with `evaluate` on a located element.

### Visual coverage

Capture both themes at touch widths 390 and 768 and mouse widths 1024, 1280, 1440 and 1920. Include compact density at 1440. Check that every tab, including record tabs, fits its label and stays separate before capturing the page.

Cover authentication, dashboard and top bar, cards, lists and no matches, subscriber and comment filters, sheets and selection, Create, Edit with aside and action bar, View, wizards, repeaters and relation managers. Include action modals, sheets, deletion, command palette, toasts, errors and the collapsed sidebar.

Size full-page windows to settle sticky bars and capture the bars separately. `compactDensity` sets the shell root as the panel does. `settle` waits for deferred props, scrolls remaining skeletons into view and returns to the top. Use the [frame procedure](#renderer-checks-and-screenshots) for docs previews.

Seed dates follow the run day. Preserve geometry when hiding time-dependent content.

- `dated()` masks `<time>`, monthly audience growth and this month's writer fees. `visual.css` fixes time widths and makes date input text transparent.
- For `compare_previous`, hide the figure (`dl:has(> dt + dd + dd) > dd:first-of-type > span:first-child`) and comparison (`dd + dd`) and keep both one line tall. Their windows count from the request time. Keep the sparkline and daily charts visible because they count from the run day.
- Hide the **Published per week** drawing. Monday buckets vary by weekday and masking leaves an edge visible behind a phone's bottom sheet.
- Use `visibility: hidden` for category labels through `data-halogen-chart-labels`. Hide the comment date titles through `data-group-row` because there is no public group hook.

Capture overlays without their background pages. Use UTC, en-US, reduced motion and a CSP bypass for `visual.css`. `csp.spec.ts` checks the enforced policy.

Chromium baselines live under `__screenshots__/{projectName}/` and WebKit's under `__screenshots__/{projectName}-webkit/`. All engines share them. Inspect expected, actual and diff images first. Only after verifying an intended appearance change run `npx playwright test --project=react visual --update-snapshots` in `conformance/browser`. Review each changed image against the feature and repeat without updates. A refactor must pass unchanged.

### Layout and accessibility

`reflow.spec.ts` walks the pages accessible to the admin and the Vietnamese editor at all six widths in both themes and browsers. Check window overflow, overlapping controls, unexplained clipping, form alignment and minimum targets of 24px for mouse and 44px for coarse pointers. Account for intentional ellipses, clamping and scrolling. The P72 detail tests measure computed styles at 1440px in both densities and 390px with touch.

`accessibility.spec.ts` runs axe across page kinds and overlays in both themes. It also checks non-text contrast, focus through visits, saves, dialogs and deletes, mouse and touch target sizes and reduced motion.

### Isolation and diagnostics

Run scenarios sequentially against the deterministic seed. Start each file with a coverage and mutations comment. Put required domain data in the seed, use run-unique names for mutations, count observed rows and restore any changed seed records. Staff `logIn` reaches `/admin/forge`. Switch to Anvil for tenancy. Use Vietnamese at `/login` and `/write/forge/drafts` with labels from `halogen/vi.json` or the portal catalogs.

Import `test`, `expect`, login, finders, density and `audit` helpers from `support.ts`. The `errors`, `run` and `renderer` fixtures track failures, unique names and renderer choice. Console exceptions and Vite requests fail unless a deliberate failure has an explicit matching pattern. WebKit can report a failed load after a visit cancels a request. The helper accounts for a cancellation on that page within one second.

`audit` rejects WCAG 2.2 A and AA violations at every impact level, including target size. Exclude a rule at a call site only when another check covers it, as the dashboard uses measured targets. Create pages through `browser.newContext` so axe can open another page. Scroll lazy charts, managers and View entries into view before waiting.

Inspect `test-results` alongside fixture output for expected, actual and diff images. Run `npx playwright show-trace <trace.zip>` for retained traces. On CI download the failed leg's `e2e-traces-<n>` artifact by zero-based matrix index.

## Finish the authorized lane

Stop only your own processes. Never modify or serve `~/Workspaces/laravel-rust`, use port 8000 or write the `laravel` database. The maintainer's `--kill-others` group can end the app when a child dies. Use private test databases and drop them and their numbered copies at the end.

Match checks to behavior. Cover pure logic, compile-time bounds, shared HTTP answers, permitted and denied requests, invalid input and unplaced package rules at their respective layers. Check isolation, ownership and smoke coverage for owned resources. Document shared opt-outs. Verify fake assertions and write origin for async work and typed helpers for pages. Keep parity declarations and both known-missing lists accurate.

Run the three contract suites for wire changes. Review generated sources, snapshots, scenes and intended visuals with their inputs. Check affected renderers and semantic browser scenarios on the engines a change touches. Rewrite affected pages and maps whole. For docs, run structural checks and affected Shop doctests. Go pages need Go Shop vet, tests and scene checks. Preview changes also need a reviewed generation, a clean `docs_previews` rerun and the renderer's previews test. Keep prose-only work to the relevant documentation checks.

For full verification, prepare the embedded outputs and run the following from each toolchain's root.

- Rust with `CARGO_PROFILE_DEV_DEBUG=line-tables-only` as in CI runs `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast` and `cargo machete`.
- Go runs `gofmt -l .`, `go vet ./...`, the lint and vulnerability tools above and `go test ./...`. Check each example and the Redirects module separately with vet and tests, including SQLite and PostgreSQL.
- At the repository root run `npm run build`, `npm run check`, `npm run types:check` and `npm test`. Include applicable budgets and browser checks. CI covers all four engines and both browsers.

Restore CI-owned outputs after the last browser check. Keep the contract and its copies, generated types, corpus, role snapshots, scenes and reviewed baselines with the sources that require them.
