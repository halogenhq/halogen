---
name: testing-halogen
description: Tests Halogen in Rust, Go, PHP and the browser. Covers where each kind of test goes, the HTTP cases that every implementation answers, builder parity, the contract's suites, the assistant's cases, programs that must not compile, renderer conformance, The Forge's feature tests, package fixtures, the docs' samples and previews, Playwright scenarios and accessibility, and what each CI job runs. Use when adding or changing a test, a fixture, an HTTP case, a corpus file, a parity declaration or a preview scene, when a CI job fails, or when deciding which checks a change needs.
---

# Testing Halogen

Start from who observes the behaviour. What every implementation owes the user is an HTTP case. What one implementation shows is a feature test beside the magazine feature that uses it. Pure logic has a unit test.

| Area | Where |
|---|---|
| The HTTP cases: their format, their runners and their areas | [HTTP cases](references/http-cases.md) |
| Feature tests in The Forge: context, database, assertions, tenants, queued work, the stack of a debug build | [Forge tests](references/forge-tests.md) |
| The assistant's stream, its providers, its script and its fake, and the development server | [Assistant](references/assistant.md) |
| The fixtures of `rust/halogen/tests` and what each file covers | [Package fixtures](references/package-fixtures.md) |
| The docs' samples, the frozen previews and the preview frame | [Samples and previews](references/samples-and-previews.md) |
| The scenarios that every renderer passes, and how to write one | [Renderer scenarios](references/renderer-scenarios.md) |
| Playwright: projects, sessions, layout, accessibility | [Browser](references/browser.md) |
| What each job of `ci.yml` and `nightly.yml` runs | [CI](references/ci.md) |
| Where a feature belongs in The Forge | `halogen-components` |
| The bundle's build, the copies and the frontend's lints | `halogen-frontend` |
| `#[laravel::test]`, factories, fakes, `freeze_time` | `testing-laravel-rust-apps` |
| `laraveltest`, `webtest`, factories and fakes in Go | `testing-laravel-go-apps` |

Start with `docs/testing/index.md#checking-the-whole-panel` for application tests. It links to the helpers in `halogen::testing` on docs.rs and `halogentest` on pkg.go.dev. For Go conventions, read `writing-halogen-go-packages` and `docs/testing.md` in the resolved `go.laravel.com` module.

## Choose the layer

Cargo runs in `rust/`, Go in `go/` or the module that the row names, and npm at the repository's root.

| What to verify | Where | Targeted check |
|---|---|---|
| Pure logic | `#[cfg(test)]` modules, adjacent `_test.go` files, `*.test.ts` | `cargo test -p <crate> --lib <name>`, `go test ./<package>` |
| What every implementation answers | `conformance/http/<area>/` | `cargo test -p halogen-demo --test conformance -- <area>/`, `go test ./tests/conformance` in the Go Forge |
| What the development server answers | `conformance/dev-mcp/cases.json`, and `search.json` for the docs search | `cargo test -p halogen-demo --test panel dev_mcp`, `go test ./tests/panel` in the Go Forge, `vendor/bin/pest tests/DevMcpTest.php` in the PHP Forge |
| A builder's JSON | `conformance/corpus/v1/` and each language's declarations | `cargo test -p halogen --test parity`, `go test ./halogentest/parity` |
| The wire types | `contract/v1`, the corpus and `conformance/contract` | `npm test --workspace @halogenhq/conformance`, `cargo test -p halogen-schema --test contract`, `go test ./schema` |
| Expressions, field states, wire names, stored names, averages, stat ranges, the standards' codes, icon sets | `conformance/vectors/` | Each backend's unit tests, and core's for expressions and field states |
| What a run streams, and the message that core builds of it | `conformance/assistant/streams/` | `cargo test -p halogen --lib assistant::transcript`, `go test . -run StreamCase`, `npm test --workspace @halogenhq/core -- assistant-stream` |
| What a provider sends and reads on its wire | `conformance/assistant/providers/<wire>/` | `cargo test -p halogen --lib assistant::providers`, `go test ./assistant` |
| What a generator writes | The unit tests of `rust/halogen/src/console/` and `go/console/` | `cargo test -p halogen --lib console`, `go test ./console` |
| A rejected program | `tests/ui/` of `halogen` and `halogen-macros` | `cargo test -p halogen-macros --test ui`, `cargo test -p halogen --test ui --features search` |
| An accepted program | `tests/compiles/` of both crates | `cargo test -p halogen-macros --test compiles` |
| A macro's own error | Unit tests in `rust/halogen-macros/src/` | `cargo test -p halogen-macros --lib` |
| A panel that The Forge has no place for | `rust/halogen/tests/`, Go's `_test.go` beside the package | `cargo test -p halogen --test <file>`, `go test .` |
| What every renderer does | `packages/conformance/src/`, one suite for each area | `npm test --workspace @halogenhq/react -- src/conformance/<area>`, then Vue's and Svelte's |
| A renderer's bundle | Each backend's assertion | `cargo test -p halogen-react --test conforms`, `go test ./react`, `vendor/bin/pest react/tests` |
| The magazine's behaviour | `tests/<area>` of each Forge | `cargo test -p halogen-demo --test posts`, `go test ./tests/posts` in the Go Forge |
| The docs' pages and samples | Shop, its docs crates and Go Shop's `docs/` | [references/samples-and-previews.md](references/samples-and-previews.md) |
| What only a browser shows | `conformance/browser/` | [references/browser.md](references/browser.md) |

- **A resource defined in a test** is a fixture of misuse, a hostile configuration, a race or a security opt-out. Everything else uses a resource of The Forge.
- **Expected values** come from the contract and Halogen's rules, never from what one language printed.
- **Async work** ships with the assertion over its fake, in the same change (D35).
- **The framework itself** needs no test here.

## What to run

Before a push, run the format, the lint and the types of what you changed, as `AGENTS.md` lists them, and the targeted check of the table above. Leave the suites and the builds to CI (D72). A pull request runs the jobs of the paths that it changes. [CI](references/ci.md) says what each job runs and what the night adds.

## Before a test that reads the bundle

Tests embed the bundle, the stubs, the catalogs, Lucide's drawings, The Forge's catalogs and asset module, and the docs that `halogen:mcp` serves. The committed copies lag behind a change to their sources, so a local run of such a change builds them first with `npm run copies`, and puts them back with `npm run copies:restore` before the commit. `halogen-frontend` lists the copies.

## What a test may write

| Output | Who writes it | What to do |
|---|---|---|
| Compile errors in `tests/ui/*.stderr` | `TRYBUILD=overwrite`, on the pinned toolchain and lock file alone | Review the wording, then commit |
| Rust's `tests/snapshots/<slug>.<role>.json`, Go's `testdata/snapshots/<slug>.<role>.json` | `assert_schema_snapshot` and `AssertSchemaSnapshot`, which rewrite a stale one and fail, and write a missing one, which fails where `CI` is set | Review the diff, rerun, commit |
| The builders' part of `conformance/previews` | `HALOGEN_WRITE_SCENES=1` on [Rust's preview tests](references/samples-and-previews.md#change-a-scene) | Review the diff against the contract, then commit |
| The corpus, the HTTP cases | Nobody: every implementation only reads them | Change the case by hand, from the contract |

## A change to the wire

A change to `contract/v1` refreshes the embedded copies and what is generated from them, at the repository's root:

```sh
node scripts/copies.mjs copy contract/v1
(cd go && go generate ./schema)
(cd php && composer icons)
npm run contract:types --workspace @halogenhq/core
```

Commit the copies, `go/schema/icons.go`, `php/src/Schema/Icon.php` and `packages/core/src/contract.gen.ts` with it. Then change the types in `rust/halogen-schema`, `go/schema` and `php/src/Schema`, add the presence cases and the corpus file, and declare the file in each implementation. `npm run copies:check` fails while a copy differs. `contract/README.md` says which changes v1 allows and when the corpus is frozen again.

### The contract's suites

Each validates the same corpus and presence cases offline: `packages/conformance/src/contract.test.ts`, `rust/halogen-schema/tests/contract`, `go/schema/contract_test.go` and `php/tests/Contract`. The backends also read each value into its type and compare what it writes back, and a failure names the JSON pointer.

Rust and PHP also write values from each definition, so every property and every member of a union is read and written back without a case or a test of its own. A definition without a Rust type is listed in `samples.rs`.

A presence file gives a `ref`, a valid `document`, and a case for a field that is absent, `null` or a value. A definition that gains such a field is registered in Rust's `presence_round_trip` and Go's `presenceReader`. The suite fails on one that it doesn't know.

## Builder parity

Each file of `conformance/corpus/v1/` holds the cases that every language's builders must produce. The file's name is the declaration's key:

- **Rust:** `rust/halogen/tests/parity/declarations.rs` gives a `Built` for each case of the file, with the part that the builders made: a form, an infolist, a table, a resource, a dashboard or the widgets' data. `main.rs` compares the parts.
- **PHP:** `php/tests/Parity` declares the files that `php/tests/ParityTest.php` builds.
- **Go:** `go/halogentest/parity/` registers `"v1/<file>.json"` in its `conformance.Declarations`, a function that returns `[]conformance.Parts`.

Two files in `conformance/parity/` say what differs:

- `known-missing.json` lists `{language, file, phase}`: a file that a language doesn't build yet. The entry leaves with the change that builds it.
- `accepted.json` lists `{language, file, replace, note}`: a difference on purpose, as values at JSON pointers, with the reason.

A corpus file that a language neither builds nor lists fails the run. When a builder disagrees with the corpus, the builder is what you look at first. Add a state as a case of a file of its own or of an existing one by `contract/README.md`'s rules.

`conformance/corpus/case.schema.json` describes a case: its scene, what to `click`, and what the renderer must then show, as `expect`. `npm run case:types --workspace @halogenhq/conformance` writes its TypeScript.

## Programs that compile or don't

- **`tests/ui/`** holds only what the compiler must reject, run by `ui_compile_fail` in `tests/ui.rs`. Each case's `.stderr` is the compiler's wording on the toolchain of `rust/rust-toolchain.toml` and the committed lock file.
- **`tests/compiles/`** holds what must be accepted, as modules of one crate. A program that compiles is an ordinary test there, beside the assertion on what it built.
- A macro's unit test checks the error that a declaration reports, never the emitted tokens.
- Shop's `tests/compile_fail/` holds the rejected samples of the docs.
- Go's counterpart is the joined error that the panel's `Register` returns.

## Renderers

- `halogen::testing::assert_renderer_conforms::<R>()`, `halogentest.AssertRendererConforms(t, renderer)` and `assertRendererConforms($renderer)` of `InteractsWithPanels` check a renderer's embedded bundle: its files, the schema version, a chunk for each page, the shared modules and the stubs.
- The suites of `@halogenhq/conformance` run every scenario in each renderer. A behaviour that a user sees goes there, written once. [references/renderer-scenarios.md](references/renderer-scenarios.md) lists the suites, the helpers and the rules.
- `runPluginElements`, from `@halogenhq/conformance/plugin`, does the same for a plugin's custom elements. `frontend` runs the Headline notice plugin's cases on the packed packages, and `nightly.yml` the generated plugin's.
- A panel's neutral tests use the fixture renderers: `rust/halogen/tests/support/renderer/` and `halogentest.NewFixtureRenderer()`.
- A renderer's own Vitest tests hold what its framework alone does: a hook, a store, a chunk or a count of renders. `halogen-frontend` describes their setup.
- Query by role, label and text. Use a `data-halogen-*` hook only to test the hook.
- Wait for lazy chunks before you query: `vi.dynamicImportSettled()` in `act`.

`packages/core/src/tokens.test.ts` holds the tokens to their contrast in both themes, and text entries to the 16 pixels under which iOS zooms in. When it fails, fix the token.

## Before you finish

- The test fails without the change.
- The denied role, the other tenant and the invalid input each have a case.
- A builder state that you add has its corpus case and a parity declaration in each language, or a `known-missing` entry with its phase.
- A change to the assistant's stream or a provider's wire has its case in `conformance/assistant/`.
- Stop only the processes you started, and drop the databases you made. Run a server on a free port of 8001 or higher.
- A change to what a browser shows in the Go or the PHP Forge alone runs `nightly.yml` on its branch, since a pull request starts the Rust Forge. Add `-f full=true` for Vue, Svelte or WebKit.
