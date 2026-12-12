---
name: testing-halogen
description: Verify Halogen in Rust and Go with unit and compile-fail tests, the contract and its presence cases, builder parity, the HTTP conformance cases, renderer contracts and conformance, Shop doctests, smoke cases and docs preview scenes in both editions, typed Forge feature tests in both editions across database engines, and browser accessibility and visual checks on every engine. Covers the contract checks of every page a test reads, full visits, partial reloads and lazily loaded lists, tenant and panel scope, asynchronous fakes, export planning and failures, generated artifacts and the copies each backend embeds, CI's required checks and the bench's baselines, screenshot sizing, selectors and safe local environments. Use for test changes, lane verification and diagnosing failures.
---

# Verifying Halogen

Choose tests by the behavior's owner and the magazine record that uses it. `AGENTS.md` defines where coverage belongs and when a test is warranted. Read the implementation and `docs/rust/testing/index.md` for Halogen's typed test kit. For Rust framework APIs, load the installed `testing-laravel-rust-apps` skill: it covers `#[laravel::test]`, acting_as, factories, fakes, app.job/app.callback and freeze_time. For Go, Laravel for Go's own testing guide (`docs/testing.md` in the `go.laravel.com` module) covers `laraveltest.New`, `RefreshDatabase`, `SeedOnce`, `ActingAs` and `webtest`, and `writing-halogen-go-packages` covers the module's test kit beside its code.

Halogen has two backends over one contract, and the repository keeps one root per toolchain:

- `rust/` is the Cargo workspace: its manifest, `Cargo.lock`, the crates (`rust/halogen`, `rust/halogen-schema`, `rust/halogen-macros`, `rust/halogen-react`) and the apps (`rust/examples/demo`, The Forge, and `rust/examples/shop`, Shop). Every `cargo` command below runs in `rust/`.
- `go/` is the Go module `halogenhq.dev/halogen`: `schema` (the wire's types, with the contract's copy in `go/schema/contract/v1`), `halogentest` (the contract validator, the runners of the HTTP cases and builder parity, and the typed helpers), `react` (the React renderer, which embeds its bundle), `lang` (the catalog), the builders, and two nested modules: Shop's Go edition in `go/examples/shop` and The Forge's in `go/examples/demo`. Every `go` command below runs in `go/` unless it names an example's directory. The module needs Go 1.27, whose `encoding/json/v2` the wire's types are written on. Its lint and vulnerability tools are `tool` directives of `go/tools/go.mod`, run with `go tool -modfile=tools/go.mod`; no `go.work` is committed.
- The npm workspace's root is the repository's root, where every `npm` command runs unless a section names another directory.

The contract, the JSON Schema files that describe the wire, is `contract/v1`. `conformance/` holds the neutral test data that every language runs: the contract's presence cases (`contract/v1`), the frozen schema corpus (`corpus/v1`), the expression and field-state cases (`vectors/`), builder parity (`parity/`), the HTTP cases (`http/`) and the browser suite (`browser/`). A published crate or Go module carries only its own directory, so each backend embeds copies: halogen-schema the contract in `rust/halogen-schema/contract/v1` and go/schema in `go/schema/contract/v1`, halogen core's catalog in `rust/halogen/resources/lang/en.json` and go/lang in `go/lang/en.json`, and halogen-react and go/react the renderer's bundle. The tests that read other neutral files read them where they live, by relative path.

## Select the test layer

| Layer | Sources and purpose | Command |
|---|---|---|
| Pure logic | Crate `#[cfg(test)]` modules, a module split into a directory keeping its tests in its `tests.rs`; Go `_test.go` files beside the package | `cargo test -p <crate> --lib <name>`; `go test ./<package>` |
| Rejected programs | halogen/halogen-macros trybuild fixtures under tests/ui; in Go, a misconfigured panel's joined boot error | `cargo test -p halogen -p halogen-macros --test ui`; `go test ./...` |
| Macro output | Each resource-macro emitter under `rust/halogen-macros/src/resource/`, with unit tests of the tokens it emits | `cargo test -p halogen-macros --lib resource::` |
| Renderer contract | halogen tests/renderer, custom_page_actions, dashboards and support fixture; the real bundle in halogen-react and in go/react, served from its embedded copy with no Node; in Go, the root view against halogentest's fixture renderer | `cargo test -p halogen --test renderer`; `cargo test -p halogen-react --test conforms`; `go test ./react`, `go test .` |
| Package fixtures | Panel/tenant rules and features with no honest Forge placement, including guest_access, accounts, schema_pages/TableSource and store_resources | `cargo test -p halogen --test <file>` |
| The contract | Ajv 8 in strict mode over contract/v1, the corpus with its scene props and the presence cases; the `jsonschema` crate over halogen-schema's copy and santhosh-tekuri/jsonschema over go/schema's, each with every document read into its type and written back as equal JSON | `npm test --workspace @halogenhq/conformance`; `cargo test -p halogen-schema --test contract`; `go test ./schema` |
| Generated wire types | json2ts writes core's contract.gen.ts from contract/v1, and core's `check` fails when it differs | `npm run contract:types --workspace @halogenhq/core`; root `npm run check` |
| Builder parity | Each case of conformance/parity/cases.json built by its declaration and compared with its frozen corpus file: Rust's in halogen/tests/parity, Go's in go/halogentest/parity; frozen checksums, page kinds and query rules in halogen-schema | `cargo test -p halogen --test parity`; `go test ./halogentest/parity`; `cargo test -p halogen-schema` |
| Corpus rendering | The frozen corpus, which `@halogenhq/conformance` bundles, drawn through every supported version | `npm test --workspace @halogenhq/react -- corpus` |
| HTTP cases | conformance/http, run against The Forge by rust/examples/demo/tests/conformance.rs and by Go's Forge in go/examples/demo/tests/conformance, and Shop's smoke cases in conformance/http/smoke, run by rust/examples/shop/tests/smoke.rs through `halogen::testing::HttpCases` and by Go Shop's go/examples/shop/tests/smoke through `halogentest.ReadHTTPCases` | `cargo test -p halogen-demo --test conformance`; `cargo test -p halogen-shop --test smoke`; `go test ./tests/conformance` in `go/examples/demo`; `go test ./tests/smoke` in `go/examples/shop` |
| Custom elements | Framework-free conformance/elements through runElements | `npm test --workspace @halogenhq/react -- corpus` |
| Docs structure | halogen/tests/docs.rs: navigation, metadata, links, fences/previews, attachment and coverage map, the outline against the pages and sidebars, Go pages and headings against Rust's with `docs/go/known-missing.json`, Go samples as regions of Go Shop, and shared pages without server code | `cargo test -p halogen --test docs` |
| Docs compilation | Shop's library app and src/docs attachments, including READMEs; Go Shop's `docs/` packages and their tests | `cargo test -p halogen-shop --doc`, optionally filtered by `forms::TextInput`; `go vet ./...` and `go test ./docs/...` in `go/examples/shop` |
| Docs scenes | Shop build.rs/test extraction and committed previews; React's src/previews.test.tsx; Go Shop's scene test, which holds each Go sample to the Rust scene of its ID | `cargo test -p halogen-shop --test docs_previews`; `npm test --workspace @halogenhq/react -- previews`; `go test ./tests/scenes` in `go/examples/shop` |
| Domain features | rust/examples/demo/tests/<area>; go/examples/demo/tests/<area> for what The Forge in Go holds | `cargo test -p halogen-demo`, or an area with `--test posts`; `go test ./...` in `go/examples/demo`, or `./tests/posts` |
| Engine behavior | PostgreSQL, MySQL, MariaDB and SQLite: The Forge's feature tests on each engine's oldest and newest supported release, and the whole browser suite on each engine | Demo default Postgres, or `--no-default-features --features mysql` / `sqlite` with explicit DATABASE_URL; Go Shop and Go's Forge with `DATABASE_URL` set to `sqlite::memory:` or a PostgreSQL URL |
| Frontend | Core Node Vitest, renderer jsdom Vitest, workspace tsc including page-map proofs | Root `npm test`; `npm run types:check` |
| Static gates | Neutrality, Knip over the npm packages, the demo's and Shop's props types against their `.schema.json` and workspace checks; cargo-machete over the crates; go vet, golangci-lint and govulncheck over the Go module | Root `npm run check`; `cargo machete`; `go vet ./...`, `go tool -modfile=tools/go.mod golangci-lint run ./...`, `go tool -modfile=tools/go.mod govulncheck ./...` |
| Browser | conformance/browser: Playwright, accessibility, delivery and Linux-image visuals against a Forge on the engine it was built for | Run from conformance/browser as below |

Use root `npm ci` to install every workspace from the single lock file. Root `check` starts with neutrality and Knip, then `props:check`, which regenerates the demo's and Shop's `.schema.d.ts` with json2ts and fails on a difference, followed by workspace formatting/lint, strings, agent/replaced-library absence, registry/value checks and the browser suite's selector lint; it runs no Cargo or Go tool. Its renderer bundle and tree checks inspect `packages/react/dist/panel`, so run `npm run build` before `npm run check`. Root `types:check`, `test` and `build` invoke workspace scripts; `--workspace <name>` scopes targeted verification.

cargo-machete is the crates' unused-dependency gate, installed once with `cargo install cargo-machete --locked` and run as `cargo machete` in `rust/`. It reads `[workspace.metadata.cargo-machete.renamed]` in `rust/Cargo.toml`, which names `laravel-rust`'s library `laravel`. CI's Rust job runs it at a pinned version. The Go module's tools are pinned by `go/tools/go.mod` and its `go.sum`; `go get -tool -modfile=tools/go.mod <module>@<version>` in `go/` moves one.

### Review generated output

Role snapshots (`rust/examples/demo/tests/snapshots/<slug>.<role>.json`) and docs scenes have generating tests. When stale, a test writes the result and fails. Review that diff, rerun the test and commit these generated sources with the change that produced them: a change to a Shop sample's builder, or to what a builder emits, regenerates the scenes that show it in the same commit. The corpus and the HTTP cases have none: their expected values come from the contract and Halogen's rules, never from one language's output, so builder parity and the HTTP case runners of both languages write no file. Go Shop's scene test writes nothing either: it reads Rust Shop's scenes.

Three files follow the contract and are committed in the same commit as any change to `contract/v1`:

- Core's `contract.gen.ts` is generated from the contract, never edited: run `contract:types` and commit it.
- halogen-schema's copy, `rust/halogen-schema/contract/v1`, is copied from the contract, never edited: run `rm -rf rust/halogen-schema/contract/v1 && cp -R contract/v1 rust/halogen-schema/contract/v1` at the repository's root and commit it. The Rust suite reads this copy, so copy before running `cargo test -p halogen-schema --test contract`.
- go/schema's copy, `go/schema/contract/v1`, is copied the same way, `rm -rf go/schema/contract/v1 && cp -R contract/v1 go/schema/contract/v1`, and the Go suite and every halogentest check read it through `schema.Contract()`. A change to the wire also changes go/schema's hand-written types, which the Go suite's round trip holds to the contract.

The `frontend` job of `.github/workflows/tests.yml` fails when either copy differs from the contract. The copies are sources the change commits, not build output.

Keep released corpus checksums intact: a mismatch can signal a broken released contract. Extend a frozen version with separate case files, written from the contract, with appended checksum entries in `v1.sha256`, and map each file to its declaration in `conformance/parity/cases.json`. A language that doesn't build a case lists it in `conformance/parity/known-missing.json`, an entry of its `language`, the `declaration` and the `phase` that will build it. A difference that a language has on purpose is the case's `rust` or `go` field, whose `replace` maps JSON pointers to that language's values and whose `note` says why. A case draws one page kind, a form, an infolist, a list page (`resource`), a dashboard's widgets or a dashboard; a new page kind joins halogen-schema's corpus test, which holds each case to exactly one, in the same change. The v1 additions include chart-widgets, dashboards, file-upload-handling, filter-forms/layouts, list-items/modes, saved-views, table-pagination/query and resource-names.

Bless trybuild stderr with `TRYBUILD=overwrite` only on the minimum CI leg's toolchain in `.github/workflows/tests.yml`, using the committed `rust/Cargo.lock`. Preserve compiler and framework wording. The other legs set HALOGEN_SKIP_COMPILE_FAIL=1. A change to a bound, a trait or a type that a snapshot names re-records that snapshot on that toolchain in the same commit, and so does a moved source path after a module becomes a directory, with the message's meaning unchanged.

### Build output

The repository's build output is the renderer's bundle in each backend (`rust/halogen-react/dist` and `go/react/dist`), the catalog's copy in each backend (`rust/halogen/resources/lang/en.json` and `go/lang/en.json`) and The Forge's `rust/examples/demo/public/build`, and CI alone commits it. Each `dist` is CI's copy of `packages/react/dist/panel`, the bundle that halogen-react and go/react embed and ship, and each `en.json` is CI's copy of core's catalog, `packages/core/lang/en.json`, which halogen and go/lang embed. `rust/examples/demo/public/build` contains only The Forge's theme, `halogen/theme.css` from `build:theme`, and its asset module, `halogen-extensions.js` and `halogen/*.js` from `build:halogen`. Agent branches and pull requests contain no build output.

Build locally to test core, renderer or demo frontend changes, and to compile go/react and go/lang at all, at the repository's root:

```shell
npm run build
rm -rf rust/halogen-react/dist go/react/dist
cp -R packages/react/dist/panel rust/halogen-react/dist
cp -R packages/react/dist/panel go/react/dist
cp packages/core/lang/en.json rust/halogen/resources/lang/en.json
cp packages/core/lang/en.json go/lang/en.json
npm --prefix rust/examples/demo run build:theme
npm --prefix rust/examples/demo run build:halogen
npm run check
```

A Go change that touches no frontend source can copy the committed Rust copies instead of building: `cp -R rust/halogen-react/dist go/react/dist` and `cp rust/halogen/resources/lang/en.json go/lang/en.json`. The Forge's Rust tests need the catalog's copy too: a catalog of the Forge's own, such as its Vietnamese one, that names a key which the committed copy lacks fails the boot.

Rebuild the demo binary to embed the fresh dist, or use `APP_DEBUG=true` to read dist from disk; `npm run watch --workspace @halogenhq/react` builds straight into `rust/halogen-react/dist`. Keep the build throughout feature tests and the browser suite. The integrator in `.claude/workflows/halogen-phase.js` follows the same order: it keeps the local output for the browser suite and restores it immediately before committing, after the suite finishes.

After every test that needs the build, restore the output to HEAD immediately before committing. Cleaning also removes added hashed chunks:

```shell
git restore --source=HEAD --staged --worktree -- rust/halogen-react/dist rust/halogen/resources/lang/en.json go/react/dist go/lang/en.json rust/examples/demo/public/build
git clean -fdq -- rust/halogen-react/dist go/react/dist go/lang/en.json rust/examples/demo/public/build
```

### CI

CI is the gate (D8): every job of the `tests`, `assets` and `bench` workflows is a required check of a pull request, which merges only when all of them pass. A required check's workflow therefore has no path filter, since a workflow that a filter skips leaves its checks pending, and each job's name is unique across the workflows, which is why bench's first job is named `bench frontend`. A matrix job's checks carry their leg's name, such as `demo on MySQL 8.4` or `e2e on SQLite`.

The `frontend` jobs in `.github/workflows/tests.yml` and `.github/workflows/bench.yml` run `npm ci` and `npm run build`, and copy the bundle and the catalog into the crates; tests.yml copies them into the Go module too and checks every copy, the contracts' included, against its source. They clear `rust/examples/demo/public/build`, run `build:theme` and `build:halogen` into that empty directory, then upload `frontend-build` with the Rust copies and the demo's build; tests.yml also uploads `go-copies`, the Go module's bundle and catalog. The demo's Vite config keeps its outDir; without clearing, a chunk absent from the sources could survive. The `rust`, `databases`, `skeleton`, `e2e` and `mcp-authorization-server` jobs, and the bench, replace committed output with `frontend-build`, and the `go` job with `go-copies`.

tests.yml builds Rust with `CARGO_PROFILE_DEV_DEBUG=line-tables-only`, set for the whole workflow: backtraces keep their files and lines, while the workspace's test binaries leave out the full debug info that otherwise exhausts the runner's memory and disk at link time. The `rust` job runs on three legs, laravel-rust's minimum, its latest release and its `0.x` branch. The `databases` job runs The Forge's feature tests on each engine's oldest and newest supported release, PostgreSQL 15 and 19, MySQL 8.4 and 9.7 and MariaDB 10.11 and 12.3, and on SQLite. Each `cargo test` there passes `--no-fail-fast`, so one failing test binary leaves the others' results in the log; read the summary of failed targets at its end.

The `e2e` job runs the whole browser suite, its screenshots included, against the Rust Forge built for each production engine: PostgreSQL 18, MySQL 8.4, MariaDB 11.8 and SQLite, the bench's releases. Every leg runs on an arm64 runner, whose Playwright image renders as the baselines were rendered, and compares with the same baselines. A failed leg keeps its traces as the artifact `e2e-traces-<n>`, by the leg's place in the matrix from 0.

The `go` job runs with no Node. On each of three legs, Laravel for Go's minimum that `go/go.mod` requires, its latest tag and its `0.x` branch, it moves the module, Shop and The Forge to that Laravel for Go, then runs `go vet`, golangci-lint, govulncheck and `go test ./...` in `go/`, and the vet and tests of Shop (`go/examples/shop`) and of The Forge (`go/examples/demo`), each on SQLite and on a PostgreSQL service, The Forge in a database of its own.

The assets workflow runs `npm run build` before `npm run check`, `types:check`, `npm test` and the renderer's size-limit. It doesn't compare committed output with sources.

The bench runs for every pull request, every push to `main` and on dispatch, at 10,000 and 1,000,000 rows on PostgreSQL 18, MySQL 8.4, MariaDB 11.8 and SQLite, and keeps each engine's JSON report as the artifact `bench-<engine>`. A pull request's leg reads main's newest report on its engine from a push or a dispatch whose bench on that engine passed, so a run that failed, or that a newer push cancelled, never stands as the baseline, and passes it to the bench as `BENCH_BASELINE`. When none of main's last 50 runs has one, the leg fails, unless the pull request carries the label `bench-without-baseline`, which a change that adds an engine needs. The label `accept-bench-regression` lets a change that means to cost more pass its regressions, and main's next report becomes the baseline.

After a push to `main` affecting output sources, `.github/workflows/build.yml` builds from main's latest commit, copies the bundle and the catalog into both backends, checks every copy against its source, clears the demo's public/build before the demo builds and commits the copies and the demo's build as `github-actions[bot]`. Its source paths are `contract/**`, `packages/core/**`, `packages/react/**`, the demo's `resources/css/**`, `resources/js/**`, `vite.halogen.config.ts` and `package.json` under `rust/examples/demo`, and root `package.json`, `package-lock.json` and `.node-version`. The bot pushes with `GITHUB_TOKEN`, which starts no workflow run.

### Design tokens

Core's tokens.test measures D45 variables in Node across both themes, both densities and coarse-pointer overrides. Text contrast is at least 4.5:1. Control boundaries, rings, strong borders, selected fills and chart marks meet 3:1 after opacity blending; decorative borders have no contrast minimum. It checks that compact sizes decrease consistently, mouse targets reach 24px and coarse targets 44px. Layout checks cover 16/24/32px page padding, the 14rem column minimum, 320px aside, 1280px content, topbar and layer order. Fix failing token values rather than weaken assertions.

## Shop samples and docs previews

Shop (`rust/examples/shop`, library `app`) compiles guide and README samples, which it reads from `docs/rust/` and the READMEs at the repository's root. The Forge supplies feature tests and has no library docs harness. Load `writing-halogen-docs` and its Shop reference for domain data, sample conventions and whole-page writing. Application fences use `rust,standalone_crate` with hidden `# use app::*;` and an item-only hidden main. Test fences use `rust,no_run,test_harness` with app imports. An unbuilt API uses `rust,ignore` backed by an unfinished roadmap phase. A sample's model is a plain `#[model]` struct: Halogen's builders take every model's columns, so a sample declares no line beside it. Shared pages hold no Rust or Go, so they have no Shop attachment and no preview.

Use the structural test for allowed/required front matter, nonempty pages, navigation, links, anchors, rejected prose/title/description/preview-alt words, fence languages/attributes, coverage links and Shop attachments. Its edition checks hold the outline, the pages and the sidebars to each other, every Rust page to a Go page or an entry of `docs/go/known-missing.json` with a phase not done, a Go page's H2 and H3 anchors to its Rust page's in order, each Go include to a region of a Go Shop file, and the shared pages to no Rust or Go fence. Use Shop doctests for compilation. `-- --list` confirms rustdoc collected a sample at its source line.

A fence requests a preview with `{preview="<alt>"}`; `title` can share those braces after the language. Each key occurs once, and no other key is accepted. Values contain neither double quotes nor backslashes, including escapes: embedded quotes can cause rustdoc to omit a sample silently. Require nonempty alt text, a compiled `rust,standalone_crate` sample and a committed scene. `compile_fail` can't have a preview. Supported sections of the Rust edition are forms, layouts, tables, infolists, actions, widgets, resources and notifications. Front matter has no page-level preview key.

### Go Shop's samples and scenes

Go Shop, `go/examples/shop`, is the same store in Go. A Go page's samples are regions of its files, between `//#region <section>/<page>/<n>` and `//#endregion`, under `docs/<section>/<page>/`, a package per directory (`admin`, `tests`), and a region takes the ID of the Rust fence it stands beside. Its `go vet` and `go test ./...` compile every sample and run its tests' samples, and the smoke cases run against it.

`tests/scenes/scenes_test.go` holds each Go sample whose Rust fence has a preview to the Rust scene of the same ID in `rust/examples/shop/previews`, which stands for both editions:

- `scenes` maps a form, table or record action sample's ID to the resource that builds it; `TestEachPreviewedSampleDrawsItsRustScene` boots it and compares its declared form, table or record actions with the scene's part as JSON.
- `pages` maps a resource page sample's ID, such as `resources/edit-page/7`, to its resource and the URL of the page that the scene shows; `TestEachPreviewedPageDrawsItsRustScene` boots Shop with that resource and the React renderer on its seed, reads the page as the admin, and compares the page's resource and header actions with the scene's.
- `TestEachRegionWithARustSceneHasOne` fails when a region of Go Shop names an ID that has a Rust scene and neither map holds it.

A difference that the Rust scene shows and Go doesn't build is a gap of the Go edition, recorded with its phase, never a sample bent to match.

### Extraction and scene generation

`rust/examples/shop/build.rs` parses pages with pulldown-cmark, numbering every fenced block from 1. Scene names are `<section>/<page>/<n>`: the text-input page's third fence is `forms/text-input/3`, irrespective of earlier previews. Removing or adding a fence before a marked sample renumbers its scene, so a rewrite keeps the page's fences in place or regenerates its scenes, and moves Go Shop's regions with them. Extraction restores hidden rustdoc lines (`# `, lone `#`, escaped `##`). syn reads the builder into OUT_DIR modules, which `rust/examples/shop/tests/docs_previews.rs` includes and compiles. Scene functions invoke the sample's builder.

Each section's Kind determines extraction and record state:

- Forms, lists and infolists accept a corresponding resource builder, a free form/table/infolist builder or a component expression in main. Lists accept any resource. Free table/infolist builders and column/entry expressions receive a generated resource with the model's Shop policy so relations resolve. A free builder's return type identifies the model; an expression uses its first Model::column path.
- Forms show the first sample record on Edit after format_states, or empty Create for a locally declared Input struct. Infolists show the first record and repeatable View states. Lists show every record, except a sample explicitly illustrating an empty state uses none.
- Actions use the first Action<R>/ResourceAction<R> implementation. The real runner opens its modal or confirmation. Record actions use the last sample record, an open Shop order; resource actions use the list header.
- Widget free functions return database-free stats overview, stat/array or chart content, including supported Result wrappers. Resources read a resource impl and select View/Edit/Create/Index from infolist/header builders or the docs page. View uses the first record; Edit uses the last.
- Notifications extract the first `Notification::new` chain before send/send_to_database/broadcast. Literal builders work. Referenced plain string/integer/bool parameters get defaults; computed locals, record/user parameters and self get no value. A toast is serialized without delivery.

Sample implementations provide seed-derived records, loaded options and relationship labels by path. Repeater/builder paths include items.product_id/page.product.product_id. Repeatable entries wrap items as `{ "values": …, "urls": {} }`.

For record scenes, list_state applies default sort and subsequent levels, grouping, default filters and requested tab badge counts. chosen_query provides an illustrative user sort or group. Prepared records use key tiebreaks, and groups/counts arrive as server props. Explicit implementations handle date groups and scene-specific query-filter/tab predicates. Keep them faithful to the samples; the frame performs neither database queries nor server visits.

```shell
cargo test -p halogen-shop --test docs_previews
```

Scene comparison is semantic JSON comparison. The test writes missing/changed scenes under rust/examples/shop/previews, removes obsolete files and fails on drift. Its `missing` check walks named fields, columns and entries through layouts against top-level record keys, using the Edit/View record or first list record. Named containers own nested values: inspect their items and later list rows yourself. Empty lists/Create forms, action inputs, widgets and notification toasts skip this value check. Add missing values to the model's Sample; don't alter the docs builder to conceal them.

Review generated and deleted scenes, correct sample data and rerun cleanly. Commit scenes with their pages and with the builder changes they show. Serialization can't prove appearance, callbacks or server interaction. Record-dependent `computed`, `default_with` and `icon_with` closures don't run. An Edit default can't illustrate Create behavior, and expressions need the fields they read in the form. Omit a preview marker when its option can't appear. A different illustrative sample requires a complete page rewrite.

### Renderer checks and screenshots

```shell
npm test --workspace @halogenhq/react -- previews
```

`packages/react/src/previews.test.tsx` eagerly loads committed scenes and requires at least one. It mounts each through scenePage/SceneView in `preview/scene.tsx`, the binding shared by conformance and the frame. After waiting for lazy content and nonempty body text, it rejects unknown components and console errors. Widget scenes disable ResizeObserver to give Recharts its initial jsdom size. A lone icon supplies no text for the wait.

Toast tests stub `scrollHeight`/`offsetHeight` and a ResizeObserver that reports targets on observation and on request. They prove the scene box uses content height while the toast enters and follows later changes to content parts, including font loading and narrower frames.

The `atRest` tests exercise `preview/rest.ts` with stubbed animation frames, fonts, `getAnimations` and the loading count. They exercise successive loading/font/finite-animation waits and ignore endless spinners. A mounted toast scene holds back `toast()` with a `vi.mock` of `@/lib/toast`, representing delayed icon/actions code, to verify that rest awaits the toast. `src/components/suspense.test.tsx` checks that a boundary from `@/components/suspense` counts as loading from fallback to content. Browser geometry and alt-text accuracy require separate inspection.

Build the frame with `npm run build:preview --workspace @halogenhq/react -- --outDir <folder>`. Inspect `?scene=<section>/<page>/<n>` in both appearances at the site's poster/reserved-height widths: 286px below `md`, 433px from `md` to `xl`, and 661px from `xl`. The widest docs column is 898px.

Wait for `{ halogenPreview: { ready: true } }` before capture. When opened alone, the frame is its own parent and a window `message` listener receives this post. Ready requires a committed first render and a drawn frame without pending content, fonts or finite animations. Pending content includes Suspense fallbacks, icon placeholders and toasts awaiting code; toast entry is a finite animation. Size the screenshot to the document height reported by ResizeObserver and remeasure after width changes. Arbitrarily tall viewports misplace edge-fixed dialogs/toasts. Action/notification scenes reserve measured overlay/stack height, and the frame clears the shell's full-window minimum.

Treat a post-ready height change without input as a scene defect: the website has reserved the resting height. Investigate with `vite preview --config vite.preview.config.ts --outDir <folder>` on a free port. Use Playwright `page.route` to delay chunks/fonts such as `notification-actions-*.js` and `*.woff2`, and record protocol messages. At `ready`, the scene must be drawn and send no later height message without input.

Check alt text against rendered labels, values, icons, colours, disabled states, density and nesting. Toast previews persist at the default bottom-end placement and can't show expiry. An option requiring a 48rem/56rem container or the `md` viewport appears at best in the widest docs columns, never the 286/433/661px posters; give it no preview marker. The docs skill owns authoring; the frontend skill owns frame protocol.

## The contract

`contract/README.md` states the contract's rules. Three suites test it, over the same files, offline:

- `packages/conformance/src/contract.test.ts` compiles every file of `contract/v1` with Ajv 8 (`ajv/dist/2020`) and `ajv-formats` in strict mode, then validates every corpus case's parts, its scene props and every presence case.
- `rust/halogen-schema/tests/contract.rs` registers the files that halogen-schema embeds from its copy (`halogen_schema::contract`) with the `jsonschema` crate, validates the same documents, and reads each into its Rust type and writes it back. A corpus case's scene props are checked against the prop of the page props that holds them, through that page's Rust props type; a scene prop that no page holds fails the suite. A difference names the JSON pointer that is dropped, added or changed.
- `go/schema/contract_test.go` does the same in Go: `halogentest.Validate` checks each document with santhosh-tekuri/jsonschema against the files that go/schema embeds, registered under `schema.ContractBase` with no loader, and each one reads into its go/schema type with `encoding/json/v2` and writes back as equal JSON. `halogentest.CorpusParts` splits a corpus case into the parts the contract describes, each with its definition, as the Rust suite does: a paginator is the list's records without them, and a query is merged over a first page with nothing searched, grouped or filtered.

halogentest compiles the contract once per test binary, in `loadContract` (`go/halogentest/contract.go`, a `sync.OnceValues`), and each definition once on first use. The first check of a package's tests pays for the compile, so a slow first test is the contract loading, not the code under test.

A presence case file names a definition (`ref`), a valid `document` of it and its `cases`: each field that may be absent or `null`, in the states `absent`, `null` and `value`. The files cover the page props and the shared props, and the nested definitions that hold such a field, such as `Panel` and `OptionForm`. Rust keeps the three apart with `Option<Option<T>>` and serde_with's `double_option`; Go keeps them apart with `schema.Nullable[T]` under `omitzero`, which writes nothing when absent and `null` when null. So a prop that a backend leaves out stays out and a `null` stays `null`. A field that gains a state gains its cases, its file when its definition has none, and its type in both backends in the same change; each suite names each definition's type, in Rust's `presence_round_trip` and Go's `presenceReader`, and fails on a definition without one.

go/schema types the built-in components and columns that its presence cases and the builders need, as `BuiltinComponent` and `BuiltinColumn` with their tag; a form, an infolist or a table holds the open `Component` and `Column`, whose props pass through as JSON, so every corpus case round-trips whatever built-ins it draws.

## Builder parity

Each case of `conformance/parity/cases.json` names a declaration and a frozen corpus file, which every language builds with its own builders and compares with the file, after the case's replacements for that language, naming the first JSON pointer that differs. Each language's coverage test fails on a case that it neither builds nor lists in `known-missing.json` for its language, a case that it both builds and lists, a built declaration that is no case, an entry without a phase, and a corpus file that no case maps. A new corpus file comes with its case and a declaration in each language, or a known-missing entry with the phase that will build it, in the same change. Never change a frozen file to match a builder: a builder that no longer builds its cases breaks the released schema.

- Rust: `rust/halogen/tests/parity/main.rs` runs the cases, and `declarations.rs` maps each declaration's name to a function that builds it with the real builders, over the test's own fixture models, and returns the documents that the file holds. `every_case_is_built_or_known_missing` is its coverage test.
- Go: `go/halogentest/parity` holds Go's declarations as a `halogentest.Declarations` map, by declaration ID, of `func(t testing.TB) []any`, which returns the file's cases. `halogentest.ReadParity(t, "../../../conformance")` reads the cases and Go's known-missing entries; `AssertCoverage(t, declarations)` is the coverage test, and `AssertBuilds(t, declarations)` compares each build with its file and validates every part of every case it builds against the contract.

## HTTP cases

`conformance/http/<area>/<case>.json` describes requests that every language's Forge answers the same, in a format adapted from Filament's: a `description`, a `persona` (a variant of The Forge's `Role`, or none for a guest), and `steps`, each a `request` and the `response` expected. `case.schema.json` describes the format. A request takes its method, path, query, headers, the page it comes `from`, a JSON, form or file body, Inertia's headers (`inertia`, `version`, `partial` with its component and `only` or `except`), `followRedirects` and a `persona` of its own. A response states the status, headers (`null` for an absent one), the redirect's path, and for an Inertia page its component, props, flash and errors. `"$any"` matches any present value and `"$etc": true` lets an object hold keys the case leaves out; every other value matches exactly. A difference that one language has on purpose is the response's `rust` or `go` field, a `replace` of JSON pointers with a `note`, and each runner refuses an accepted difference without one.

Each language's runner keeps a cookie jar per persona and sends every Inertia request with the asset version of the last page it read, unless the step names one, as the browser's client does. A GET with `inertia` is a visit, and so is a request with `followRedirects`, since the redirect it follows is one, so either needs a page read before it, and the runner refuses a case that starts with one: Inertia answers a visit without the current version with a `409`. The runner reads every page through the contract's checks (a full visit's props against its component's definition, a host's page against `HostPageProps`, a partial reload's props one at a time, the flash and the validation errors) and fails with the case, the step and each difference.

- Rust: `halogen::testing::HttpCases::read(directory)` reads a directory's cases and, with the `contract-checks` feature, validates each against `case.schema.json`; `case(name)` returns one, and `HttpCase::assert_passes(&app, act_as)` runs it. `act_as` turns a request and a persona into the request of that persona's member.
- Go: `halogentest.ReadHTTPCases(t, directory)` reads and validates the cases; `Names()` lists them, `Case(t, name)` returns one, and `HTTPCase.Run(t, client, actAs)` runs it against a `*laraveltest.Client`. Each persona gets its own browser from the client's `NewBrowser()`, which `actAs`, a `halogentest.ActAs`, logs in as the seeded staff member who first took the persona's role; `halogentest.ActAsFirst[U](t, ctx, column)` is that function for a seed whose users hold their role in a column. Every step goes to the host of the application's `APP_URL`, which a page's absolute URLs name, with the cookies of its persona's step before it. A full visit's page is read from its `data-page` script, an Inertia visit's from the JSON body.
- Go's `HTTPCases.RunEach(t, names, missing, open)` runs each case as a subtest through the client and `ActAs` that `open` returns for it, a client on the seed in a database of its own. `halogentest.ReadKnownMissing(t, path)` reads a runner's known-missing list: a listed case is skipped with its phase while it fails and fails its subtest once it passes, so the list shrinks as the backend catches up, and a listed name that isn't a case fails the run.

The Forge's `tests/conformance.rs` runs every case outside `smoke/` against one seed: its app seeds once with `seed_once(app::seeders::database)`, so record keys match the seed's, with a fixed `APP_KEY` so that the seeded copy's encrypted columns decrypt in every run. It acts as the first staff member with the case's role, and `every_case_runs` fails when a case file has no test. The Forge in Go does the same in `go/examples/demo/tests/conformance`, through `tests.New`, The Forge's client on its seed with the same fixed key, `RunEach` and `ActAsFirst[models.User](t, ctx, "role")`, and lists each case it doesn't pass yet, with its phase, in `tests/conformance/known-missing.json`. Shop runs `smoke/` the same way in both languages: Rust Shop's `tests/smoke.rs`, and Go Shop's `tests/smoke`, seeded once with `laraveltest.SeedOnce` beside `RefreshDatabase`. A case states what the contract and Halogen's rules give, never what one language answered: write the expected values first, then run the case.

## Renderer contracts and conformance

`halogen::testing::assert_renderer_conforms::<R>()` holds a renderer to the renderer contract: its ID is a plain name, it was built for this Halogen's schema version, its bundle holds `app.js`, `app.css`, `fonts.css` and a Vite manifest that parses, each shared module's entry, Halogen's and its own, is a file of the bundle and an entry of the manifest, each page of `PageComponent::ALL` is an entry of the manifest under the renderer's `PAGES` directory whose chunk is in the bundle, it has a stub of each of the contract's names, and its stylesheet is a file of its npm package. halogen-react's `conforms` test runs it on the real bundle, so a page that the renderer stops building, or a chunk left out of the copy, fails there before any browser loads it.

The test-only fixture at rust/halogen/tests/support/renderer covers neutral panel roots, import maps and vendor delivery. It checks refusal without a renderer, incompatible schemas/missing files, custom-page header actions and non-dashboard home behavior. Keep it aligned with the renderer contract.

In Go, `halogentest.NewFixtureRenderer()` is the same kind of fixture: a static bundle with an empty module for each file and shared entry, a stylesheet and a manifest, served under `/vendor/halogen-fixture/`. A test of the module that draws no page lists it where an application lists its renderer, which proves the panel assumes nothing of a framework; the root view's tests (`go/views_test.go`) and the locale tests use it. It is never offered to hosts. `go/react/react_test.go`, package `react_test`, registers the real renderer in a laraveltest application and proves, with no Node, that its embedded bundle is served under `/vendor/halogen-react/`, that its hashed chunks are cached for good with no `?id=`, that its stylesheet is a file of the package, that the panel preloads the chunks the entry imports, and that every module of the import map, Halogen's half (`react.HalogenModules`) and React's, is an entry of the bundle's manifest that the application serves.

Framework-free runCorpus/runElements accept renderer mount bindings. React's corpus.test.tsx uses scenePage/SceneView for real forms, infolists, lists/relation tables, widgets, dashboards, render hooks and custom-page actions. Testing Library DOM events drive the suites, which reject console errors and WCAG 2.2 A/AA axe violations.

Select elements by role, label and text. Use a data-halogen hook with whole-text assertions only when the hook is itself the contract, such as chart labels. Corpus checks reject other query kinds. runCorpus keeps supported versions and N-1 behavior and compares lucide with LUCIDE_VERSION. runElements covers naming, properties, change/blur/live state, column/entry values, widget/hook props and page layout/header actions. Shell, tenant and navigation props need renderer/browser coverage outside the content corpus.

Wait for lazy controls, layouts, actions, entries and table parts before synchronous queries, in both cold and warm runs. Put renderer-specific behavior in Vitest. The neutral crates, the Go module outside `go/react`, and the neutral packages can't name react/tsx/jsx/vue/svelte in tests, messages or manifests, or depend on their adapters. Keep fixture names neutral and root neutrality gates intact.

## Package fixtures for panels and tenancy

Fixture users implement Authenticatable and a UserProvider returning nobody; acting_as authenticates requests. Constant FORGE/ANVIL tenants implement RouteModel/RouteParam/HasKey/Tenant. Store-resource fixtures use in-memory container stores and the resource macro. A fixture's policy that has a `view` method says so with the macro's `view = true`, or its `update` authorizes the View page. A paged store lists its row's key in `SORTABLE`, and a header Create action needs the store's `Capability::Create` and a create page: the panel's boot checks and abilities hold fixtures to the same rules as a host's resources. `halogen` names no database driver: its tests build with the driver feature that its dev-dependencies enable, as a host's driver feature completes it.

| Fixture | Rule |
|---|---|
| panels | Distinct PanelId types with one user type, handlers, url_in and page registration; second panel via panel::<Write>() |
| actions_in_panels | Action placement per panel, 404 outside registration, both runs in one typed-kit test |
| tenancy | 404 for missing/nonmember, default redirect and waiting-member registration/403 |
| tenant_domain | Explicit tenant hosts, absolute redirects and panel-owned APP_URL pages |
| billing | Subscribed Forge versus unsubscribed Anvil |
| discussions_in_panels/activity_log_tenants | Tenant-keyed storage/delivery/access and activity context, and a resource `without_activity_log` |
| resources_with | `Panel::resources_with`: a plugin's header, record and bulk actions and column on every resource, each under its resource's policy, with action names apart from the built-ins' (the boot refuses a clash) |
| tenant_isolation | Isolation/ownership helpers on scoped stores and should_panic for omitted tenancy::key |

StoredRecords reads what is stored past every scope. Halogen implements it, with HasKey, for every `laravel::model::Model`, reading the model's table on its connection; the fixtures' constant tenants and store rows, which are no models, implement both by hand. Select tenancy with app.halogen().tenant(&FORGE) or an explicit URL. Inertia visits send x-inertia and page().version to avoid 409. Page-returning writes use submitted_from; JSON requests accept application/json. Before assert_notified, follow redirect-flashed toasts with cookies to a Halogen page.

## Domain tests in The Forge

Test magazine behavior in rust/examples/demo/tests/<area> on the record that needs it, and in go/examples/demo/tests/<area> for what The Forge in Go holds. Keep each README's inventories of personas, logins, layout, coverage and typed helpers' first uses aligned. Use halogen-components for placement. Test-local resources model misuse, hostile configuration, races or security opt-outs. Features without an honest placement use crate fixtures; TableSource pure logic also uses source.rs unit tests.

Each Rust area is a test crate with main/topic files and support: posts, comments, taxonomy, events, audience, media, staff, activity, pages, panel, tenancy and portal. Each Go area is a package of `go/examples/demo/tests` (panel, posts, taxonomy, staff, audience, events, smoke and conformance), with The Forge's client in `tests.New`.

| Area | Coverage |
|---|---|
| tenancy | Every title-owned resource's isolation, membership, forged ownership/related keys and title-aware background work |
| portal | Magazine login/drafts/signup/waiting state/title switch/SubmitForReview across panels |
| posts/uploads, events/slides | Cover/content images and meetup slides |
| events/speakers, audience/issues | Nested headshots/sponsor logos |
| posts/table | Weekly groups, multi-sort/tabs/custom reading-time/query filters |
| comments/queue | Moderator-zone day groups and cursor scroll |
| audience/subscribers | Column searches/builder segments/paging/matching-record exclusion/queued unsubscribe |
| taxonomy/categories | Client sorting/search |
| posts/comments saved_views | Shared/private/default views scoped by title |
| posts/audience export/import | File and row workflows |
| pages dashboard/calendar | Dashboard and handlers in both panels |
| panel boot_check/doctor | Nullable cursor refusal and index requirements |

Run assert_resource_smoke for allowed roles and assert denied roles, and in Go `halogentest.AssertResourceSmoke` in `tests/smoke`. Install tests run generators on fixtures, including renderer/theme/panel generation. Redirects plugin tests use assert_plugin_conforms with its custom-element notice across renderers. Add resources/helpers to smoke coverage and README maps.

Every Rust area includes `#[path = "../support/mod.rs"] mod support;`. Support provides forge/anvil, verified MFA staff, Masthead role matrices, ActingAsStaff for requests/form actions/state, challenge constants/execution, draft/pending_comment/new_post defaults, query listening and failing notification storage.

### Context and deterministic records

Staff requests use tenant(&forge) at /admin/forge. Nonadmin Anvil users require membership; admins reach every title. Login, challenge, confirmation and ending impersonation stay at /admin. Give owned records an explicit publication or recycle forge factories so nested factories share it. An isolated factory otherwise creates another title and can leave the expected list empty. A Go test that reads a record by slug names its title too, since The Anvil has sections and tags of the same slugs and PostgreSQL returns rows in no fixed order.

Enter `app.halogen::<User>().tenant(&forge).scope(async || ..)` for direct resource methods, resource/page/action URLs and QueuedImport::store outside requests. export_rows/export_rows_with/import_row enter TestPanel context themselves. Origin restores panel/tenant for jobs, callbacks and workflow steps; app.job/app.callback/run_import_workflow/deliver_discussion_notification require no extra scope. Host jobs inherit hidden context. Admin smoke uses the default tenant with recycled records and panics if that default is absent.

Give every owned resource assert_tenant_isolation against a foreign row and assert_tenant_owns against forged ownership/related IDs. Ownership helpers clear filters and cover a tab, including default-hidden rows. Explain shared without_tenant_scope omissions in the coverage map: staff, meetups, venues, agenda items and redirects. Portal tests use panel::<Write>().tenant(&forge), Vietnamese and acting_as without MFA. Run shared actions in both panels, test denial outside registration, and keep saved views/widget caches tenant-specific.

Set DATABASE_URL explicitly: a PostgreSQL URL, `mysql://` or `mariadb://` with the `mysql` feature, or a SQLite file such as `sqlite:///tmp/halogen_demo.sqlite?mode=rwc` with `sqlite`, as CI's SQLite leg does. refresh_database creates suffixed databases without altering the named database; on SQLite they are numbered files beside the named file, which tests in parallel use apart since laravel-rust 0.3.0 (U31). Check NULL-last ordering, MySQL/MariaDB accent/case folding and SQLite ASCII case folding (D41). Cover SQL date buckets/grouping, cursors and views on every engine. Explicit searched email values prevent accidental factory matches. Go's `RefreshDatabase` likewise borrows numbered copies beside the database that `DATABASE_URL` names, and gives each client its own in-memory database on SQLite; a local PostgreSQL run names a database of its own, never one that another run or the maintainer uses.

Freeze time around windowed throttles. The sixty-per-minute upload test makes 61 requests within one frozen minute. Set panel/viewer zones explicitly: The Forge defaults to Asia/Ho_Chi_Minh, and date-group tests cover Hanoi and Berlin.

### Requests and assertions

Use typed requests: `tenant(&forge).index::<PostResource>()`, `FormData::new().set(Post::title, ..)` and `call_page_action::<SettingsPage, PurgeCache>(())`. The framework's assert_inertia().component looks under host resources/js/pages and is unsuitable for panel pages.

Typed sort/filter requests use sort, filter, sort_relationship and filter_relationship. Renamed/query filters use filter_named; computed columns use sort_computed. Multi-sort, groups, tabs, column searches and cursors use query pairs. Custom form/query-builder filters encode nested JSON constraint/operator/value keys and .inverse. Encode Or positions as keyed objects to prevent arrays collapsing into []. Assert cursor scroll/merge metadata and client props containing all records. Matching bulk helpers take all-match or except keys.

A list whose table is `lazy_loaded()`, such as the subscribers', paints without its records and asks for them right after. Call `load_table()` on its page before any assertion on its records: it sends the partial reload that the page sends, with the props the page holds and its deferred ones, and asserts on the page that then holds the records beside the props it had. A list that holds its records already is its own loaded page.

save_view takes SavedViewChoice with name/default/shared/layout; update_view takes SavedViewChanges; delete_view takes an id. Writes redirect back to lists, and another owner's view returns 404. A partial reload that a test sends itself, such as a default view's, a widget's deferred load or a forced reload, carries the X-Inertia, version, partial component and partial data headers. Request form/filter/page options through their helpers and assert tenant scope. Live-state helpers set typed fields and assert_set/assert_not_set, with Edit record context.

Send staff multipart uploads to /admin/forge/uploads with JSON accepted, resource+field and optional record/action or page. Fake images and local/public storage, carry cookies, then save returned tokens, including nested paths. Pending files reside in halogen-tmp. Export helpers choose columns/format/keys; import helpers take text, bytes or workbooks and mappings. Row helpers test transforms without queues/files. submitted_from gives redirect error bags; other errors are 422 JSON. Denials derive from roles, membership and records, never emails.

assert_halogen reads a full visit's page, and assert_halogen_partial_reload the response to a partial reload that the test sent with the partial headers, as a relation manager's `reload(version)` and the hand-built widget, dashboard and View reloads are. Both decode known PageComponent props into Rust types and reject unknown fields. With halogen's `contract-checks` feature, which The Forge and Shop enable in their dev-dependencies and `halogen:install` writes into a host's, they also validate the page against the contract: a full visit's props against its component's whole definition (a host's page against `HostPageProps`), a partial reload's props one at a time against it, its validation errors and its flash, and the JSON that the global search and form-state helpers read. A page's own reload_only, load_table and widget_data reload over the page they reload, checking the merged props as that page was read. A failure names the test, the page, how it was read, each error's JSON pointer and the contract's rule, so a full visit that fails on its missing shared props points at assert_halogen_partial_reload. A unit test of the kit that reads a partial page builds it unchecked. Its assertions live in `rust/halogen/src/testing/page/`, a file for each part of a page they read: tables, forms, entries, actions, toasts and widgets, with the shared ones in its `mod.rs`. Prefer resource-typed assertions, action visibility/disabled/label/halt checks, widget visibility/data and saved_views/saved_view/missing. Use equals/has_count/missing for unsupported custom/shared/query/group/filter/scroll props. Role snapshots pin forms/tables. Diagnose status, message, component and URL before props: a 404 often means nonmembership or a foreign-title row, and a `missing` assertion passes on an error page too, so read the page's component first.

In Go, halogentest checks every page, partial reload, flash and JSON response it reads against the contract, with no feature to turn on. `halogentest.ResourceAt(url)` is a resource's list by its URL, such as `/admin/forge/posts`, whose `Store`, `Update`, `FormState` and `FormAction(name, state)` send JSON as the browser's forms do, and `SubmittedFrom(t, page)` sends them as Inertia visits from a page, whose validation errors land in that page's props for `FormPage.AssertHasFormErrors`. `ReadFormPage` reads a create or edit page for the field assertions (`AssertFormFieldExists`, `Hidden`, `Disabled`, `ReadOnly` and the rest), `ReadRelationManager` a manager's table, `CallAction`, `CallBulkAction` and `CallResourceAction` run actions, `AssertNotified` reads the flashed toasts, and `AssertCustomProps(t, component, schema, props...)` checks a custom field's, column's, entry's or render hook's props against its `<name>.schema.json`.

### Asynchronous work

D35 requires fake-based assertions with every async feature: write/security events, database/broadcast notifications, record broadcasts, queued actions/bulk batches, exports, workflow-started or stepwise imports, discussion notification/mail and panel-scoped activity presence/absence. In Go, `halogentest.AssertWriteEvent`, `AssertSecurityEvent` and `AssertActionEvent` read Laravel for Go's `eventtest` fake.

The test environment's `sync` queue runs a queued import's workflow, batch and chunk jobs inline, deep in the request that started them, with every write event's listeners on the same stack, and a test thread has 2 MiB. A listener does no heavy work per event: a plugin that compares an event's resource with one of its own computes that slug once at registration, as the Redirects plugin does in its `services`. Halogen's write path builds each large future in a call of its own and holds it by pointer, through `macro_support::boxed`: the generated `store_input` and `update_input`, the import's chunk job, batch dispatch and workflow start, and `run_chunk`'s row write; a future that the path comes to await joins them the same way. A stack overflow in an import test on one engine is this depth, never a flake: find its frames with lldb on the test binary at a lowered `RUST_MIN_STACK`, which measures the depth and is never the fix. Upstream ask U64, a `sync` job on a task of its own, would bound the depth whatever the request holds.

An export request queues its planning job. Before reading keys in list order, the plan re-checks panel access, tenant membership and policy `view_any`, then `export`. Keys freeze on the files disk in ranges of at most 10,000 (`halogen::export::RANGE_ROWS`). The plan queues one batch job per range and its callback, and runs for at most `halogen::export::PLAN_TIMEOUT` (30 minutes). Permanent denial, timeout or storage failure invokes its `failed` hook, which sends the initiator the **Export failed** database notification and deletes frozen ranges. A failed batch sends the same notification.

Under queue::fake, retrieve `queued_export_plan::<R, _>()` and execute it with app.job before assert_export_queued or queued_export can find the batch. Retrieve queued_export/queued_run jobs and callbacks and execute app.job/app.callback one step at a time, changing records/access between steps. Without the fake, the sync queue runs plan, batch and callback during the request; inspect the file and notification.

`rust/examples/demo/tests/posts/export.rs` and `rust/examples/demo/tests/audience/export.rs` execute recorded plans through `queued_export_plan`. Audience tests move a moderator to the editors' desk before planning, then assert failure, no batch and no written keys. Permanent-failure coverage asserts **Export failed** and frozen-key deletion.

Use typed global_search assertions with role-specific results. acting_as bypasses MFA; staff helpers or with_multi_factor_challenge_passed satisfy it. Exercise challenges with frozen time and app_authentication_code or the mail fake's email_authentication_code.

## Browser scenarios

The browser suite is `conformance/browser`; The Forge's README describes its setup and builds. `HALOGEN_BACKEND` chooses the Forge it serves, `rust` by default, through `backend.ts`, which names that Forge's app directory, console binary and translation catalogs. Set APP_KEY (absence returns 400), an explicit run-owned DATABASE_URL and a free E2E_PORT from 8001 upward. Build the Forge for the engine that DATABASE_URL names, `--no-default-features --features mysql` or `sqlite` beside PostgreSQL's default, as each leg of CI's `e2e` job does; on SQLite, name a file with WAL journaling (`?mode=rwc&journal_mode=wal`), as the SQLite leg does. Missing DATABASE_URL is refused to protect .env's database. Config runs migrate:fresh --seed --force, serves with sync queue and no Node on PATH, and logs mail links to SERVER_LOG. BASE_URL selects an existing seeded server with a matching log. Use the local frontend build described above and either rebuild the demo binary or set APP_DEBUG=true.

Every scenario passes on every engine. Where an engine decides an order, as a collation orders titles that differ in a space or punctuation, the scenario accepts each engine's order, as posts-table.spec.ts's alphabetical check does, rather than one engine's result.

Renderer projects use successive ports. visual.spec.ts runs in the matching Playwright Linux Docker image; other scenarios use local Chromium. Docker must be running. run-server manages the visual browser 1000 ports above the demo; arm64 baselines match Apple silicon and CI's arm64 runners. Images reside in __screenshots__/{projectName}. `--project=react` selects both React projects without consuming later file arguments; visual.spec.ts selects visuals. Mark implementation-specific cases @react and exclude foreign renderer tags elsewhere. Untagged behavior, axe, public hooks and custom elements run everywhere. Support gives vendor paths their renderer ID.

Use getByRole/getByLabel/getByText. data-halogen selectors are allowed only for the hook's contract; raw CSS/tag/data-slot/lucide selectors are prohibited. The suite's oxlint enforces no-raw-locators with an explicit public-hook allowlist. Extend it only for a warranted contract and never disable it per file. Share navigation, toast, records, columnHeaders and cards helpers.

### Visual coverage

Capture untouched seed data before mutations in both themes: touch widths 390/768, mouse widths 1024/1280/1440/1920, and compact at 1440. Cover auth/dashboard/topbar; cards/list/no-match; subscribers/comment filters/sheet/selection; Create/Edit aside/action bar and View; wizard/repeater/relation managers; action modal/sheet/delete; palette/toast/error/collapsed sidebar.

Full-page viewports must be tall enough to stabilize sticky topbar/actions, with separate shots of those parts. Set compact density as the panel does. settle awaits deferred props, scrolls remaining skeletons into view and returns to the top. Docs previews instead use the document-sized frame procedure above.

Dates are relative to the run day. Hide or mask calendar-, clock- and weekday-dependent content while keeping geometry:

- `dated()` masks every `<time>`, monthly audience growth and this month's writer fees. visual.css fixes `<time>` width and makes date-input text transparent while keeping its box.
- A `compare_previous` stat hides both figure and comparison with `dl:has(> dt + dd + dd) > dd` and keeps each one line tall. Their windows count back from the request moment across seed days, so hourly changes affect both.
- The posts list's **Published per week** uses Monday-based calendar buckets, making its bars weekday-dependent. Hide the drawing; masking leaves its edge visible behind a phone bottom sheet. Daily charts count back from the run day and stay visible.
- Apply visibility:hidden to category-axis text through data-halogen-chart-labels. Hide comment date titles through internal data-group-row because no public group hook exists.

Capture overlays without background pages. Use UTC/en-US/reduced motion and bypass CSP for visual.css; csp.spec tests the enforced policy.

Keep baselines per renderer project; one set serves every engine. For intended appearance changes, run `npx playwright test --project=react visual --update-snapshots` from conformance/browser in the configured Playwright Linux Docker image. It writes React's baselines. Inspect each changed image against its committed counterpart, and name the change that each group of new baselines follows. Refactors leave baselines intact and pass them with no diff.

### Isolation and diagnostics

Scenarios share a deterministic seed and run sequentially. Read seeded data, mutate with run-unique names, count observed rows and restore seeded records. Put required domain data in the seed. Begin scenarios with their coverage/mutations comment. Staff logIn reaches /admin/forge; tenancy scenarios switch to Anvil. Portal scenarios use /login and /write/forge/drafts in Vietnamese, with labels from halogen/vi.json or portal catalogs.

Support exports test/expect/logIn/finders/audit and errors/run/renderer fixtures. errors rejects console exceptions/Vite requests except explicit deliberate-failure regexes. audit rejects serious/critical WCAG 2.2 A/AA violations including target size. Create pages through browser.newContext because axe opens another page. Scroll lazy charts/managers/View entries into view before waiting. accessibility.spec covers non-text contrast absent from axe and 24px mouse/44px coarse targets. Diagnose kept traces with playwright show-trace and expected/actual/diff images in test-results beside fixture output; in CI, download the failed leg's `e2e-traces-<n>` artifact.

## Finish the authorized lane

Stop only your own processes. Never modify or serve ~/Workspaces/laravel-rust, use port 8000 or write the laravel database. Its --kill-others process group can terminate the maintainer's app when a child dies. Write only run-owned test databases, and drop them when the run ends.

Match checks to behavior: pure-logic units, compile-fail cases for introduced bounds, an HTTP case for what every language's panel must answer the same, Forge behavior/denial/invalid-input tests under the correct title/panel for what only one language shows, and crate fixtures for contracts/unplaced rules. Owned resources need isolation/ownership/smoke coverage; shared opt-outs need map explanations. Async features need fake assertions and preserved origin, and page features need typed helpers. A builder that both languages have gets its parity declaration in each, or a known-missing entry with its phase, and an HTTP case or parity case that starts to pass leaves its known-missing list in the same change.

Run the contract's suites when the wire changes, relevant conformance/renderer and semantic browser checks, and inspect appearance changes. Documentation requires structural tests and affected Shop doctests, and a Go page requires Go Shop's vet, tests and scene test. Previews also require reviewed generation, a clean docs_previews rerun and previews.test.tsx. Commit the contract with its generated types and both backends' copies, and corpus/snapshots/scenes and applicable baselines, with their sources. Rewrite affected documentation and maps whole under AGENTS.md. Build dist/theme/asset module and the Go module's copies for local tests and restore them after the browser suite, immediately before committing.

Full lane verification includes, in `rust/`, cargo fmt --all, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace --no-fail-fast and cargo machete, with `CARGO_PROFILE_DEV_DEBUG=line-tables-only` as CI sets it; in `go/`, gofmt, go vet ./..., golangci-lint, govulncheck and go test ./..., and the vet and tests of Go Shop in `go/examples/shop` and of The Forge in Go in `go/examples/demo`, on SQLite and on PostgreSQL; and at the root npm run build/check/types:check/test, with applicable budgets/browser checks, followed by output restoration. CI then runs the browser suite on every engine; locally, run the scenarios that cover a change on the engines it touches. A targeted prose-only task needs its documentation checks, without unrelated builds or database work.
