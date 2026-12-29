---
name: testing-halogen
description: Tests Halogen in Rust, Go and the browser. Covers where each kind of test goes, the HTTP cases that every implementation answers, builder parity against the frozen corpus, the contract's three suites, the assistant's stream and provider cases and The Forge's script, the programs that the macros accept and reject, renderer conformance, The Forge's feature tests with halogen::testing and halogentest, the assistant's fake provider and its screens, tenants, Precognition, uploads, queued work and its fakes, package fixtures, the docs' samples and frozen previews, Playwright scenarios and accessibility, and the command that reproduces each CI job. Use when adding or changing a test, a fixture, an HTTP case, a corpus file, a stream or provider case, a parity declaration or a preview scene, when a CI job fails, or when deciding which checks a change needs.
---

# Testing Halogen

Start from who observes the behaviour. What every implementation owes the user is an HTTP case. What one implementation shows is a feature test beside the magazine feature that uses it. Pure logic has a unit test.

| Area | Where |
|---|---|
| The fixtures of `rust/halogen/tests` and what each file covers | [references/package-fixtures.md](references/package-fixtures.md) |
| The docs' samples, the frozen previews and the preview frame | [references/samples-and-previews.md](references/samples-and-previews.md) |
| The scenarios that every renderer passes, and how to write one | [references/renderer-scenarios.md](references/renderer-scenarios.md) |
| Playwright: projects, sessions, layout, accessibility | [references/browser.md](references/browser.md) |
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

Before a push, run the format, the lint and the types of what you changed, as `AGENTS.md` lists them, and the targeted check of the table above. CI runs the suites and the builds (D72). Its `ci` job, which needs every other job and allows a skipped one, is the only required check. A pull request, and a push to `main`, run the jobs of the paths that they change, by the filters of `ci.yml`'s `changes` job, and a push to a line such as `release/0.6` runs them all. `browser` runs on a pull request alone (D97).

| Job of `ci.yml` | Its commands |
|---|---|
| `copies` | `npm run copies`, `npm run copies:check` and the Redirects plugin's committed stylesheet against its rebuild. It uploads the copies that every backend job tests with |
| `frontend` | `npm run check`, `npm run types:check`, `npm test`, the Redirects plugin's element cases on the packages that npm gets, and The Forge's asset module and theme, type-checked and built in a project of their own on core and the React library as npm gets them |
| `rust-lint` | `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked --jobs 2 -- -D warnings`, `cargo clippy -p halogen --no-default-features --lib --tests --locked -- -D warnings`, `cargo machete`, `cargo doc --no-deps -p halogen -p halogen-schema -p halogen-macros --features laravel-rust/database-postgres --locked` with `RUSTDOCFLAGS=-D warnings`, `cargo deny check advisories licenses sources`, and `cargo deny --manifest-path halogen/Cargo.toml --all-features --exclude-dev --config deny.toml check bans` |
| `rust-test` | `cargo nextest run <packages> --cargo-profile ci --locked --no-fail-fast` on PostgreSQL 19, in three legs. The crates' leg takes the workspace without The Forge and Shop, with `halogen`'s `dev-mcp` and `search` features, then the plugins' tests again on a SQLite file, one at a time, and the doctests with `cargo test --doc`. Shop's leg takes `halogen-shop`, then each docs crate in a run of its own, and the previews' crate last with `--build-jobs 2`. The Forge's leg takes `halogen-demo` |
| `go-lint` | `gofmt -l go`, `go generate ./schema` in `go/` with no change, then in `go/`, Go Shop, the Go Forge and its Redirects: `go mod tidy -diff` and govulncheck. golangci-lint runs on all but Shop, whose lint runs in `go-test`, after the tests whose build it reads |
| `go-test` | Two legs. The first takes `go test ./...` and `go test -tags halogen_dev_mcp ./console` in `go/`, then the Go Forge, whose cases that read the docs run with the tag, and its Redirects on PostgreSQL 19. Shop's takes `go test ./...` on SQLite, `./tests/smoke` on PostgreSQL and its golangci-lint |
| `php-lint` | Pint over `php/`, then `composer validate --strict`, PHPStan and `composer audit` in the package, the PHP Forge, Shop and the plugins, and PHPStan over the package's `tests/Fixtures/Faults`, where each fault names its error |
| `php-test` | On PostgreSQL 19, in a process for each core, each with a database of its own: `vendor/bin/testbench package:test --parallel` in the package, `vendor/bin/pest --parallel` in the PHP Forge and `php artisan test --parallel` in Shop. `pest --parallel` gives the processes one database wherever Testbench is installed |
| `docs` | lychee offline with `lychee.toml`, `npm run test:docs`, each language's rendering of the pages against its Shop, `node scripts/docs.mjs` and `npm run changelog:check` |
| `browser` | `browser.yml` against the Rust Forge, in Chromium, with the renderers whose filters in `changes` match: the one whose package changed, all three for core, the contract or the suite, and React for a backend or The Forge |

Read the job for the exact flags. `rust-test` installs cargo-nextest, and `rust-lint` cargo-deny and cargo-machete, at the versions that it pins. Go's tools are in `go/tools/go.mod`, from which CI takes golangci-lint's version and runs govulncheck.

`nightly.yml` runs the jobs below, each night on `main`, on a push to `release/X.Y.Z` and by hand on any branch, with `gh workflow run nightly.yml --ref <branch>`. A push to `release/X.Y.Z`, and a run by hand with `-f full=true`, run all of them. An ordinary night leaves out what the table says. The `ci` job, which a release waits for, needs them all but the report's: `webkit`, `links`, `upgrade` and the frameworks' `0.x`:

| Job of `nightly.yml` | What it runs |
|---|---|
| `checks` | `ci.yml` whole. An ordinary night leaves it out, since each push to `main` runs it |
| `<language> on <engine>` | The Forge, Shop and the Redirects plugin on PostgreSQL 15, MySQL 8.4 and 9.7, MariaDB 10.11 and 12.3 and SQLite (D41). An ordinary night leaves out MySQL 9.7 and MariaDB 12.3. Go Shop takes its smoke cases, as PHP Shop does but on SQLite, and PHP adds the package. On SQLite, Go also runs the assistant's tests under the race detector, and PHP the HTTP cases in one worker of Octane's |
| `Laravel <language>'s ..` | The tests on each framework's latest patch and, for PHP, on the oldest and the latest versions that `composer.json` allows. Rust leaves out the compile-fail cases, whose wording is the lock file's |
| `Laravel Rust 0.x`, `Laravel Go 0.x` | A report: the same on the frameworks' `0.x` branches. A red one is the next minor's port. A release branch doesn't run them |
| `first install` | `.github/actions/first-install` runs the `sh` blocks of the pages "Installation" and "Quickstart" in order, in the application that the page makes or in one from `laravel new`. `follow.sh` holds the edits that the pages ask for in prose, each after the command before it, so a page that changes a command with an edit after it changes the script too. It opens the panel signed in, is refused a product without its price and creates one. On `commit` it installs the checkout, and `generate-rust.sh` or `generate-go.sh` then builds and tests the other generators' output. On `released` it installs the latest release with the pages of its `release/X.Y` branch, which a release branch leaves out |
| `upgrade` | A report: the same action on `upgrade`. It follows the released pages, turns on what keeps tables, moves the application to the checkout by the migrations of its upgrade guide, runs the application's tests and `halogen:doctor --strict`, opens the panel with the rows from before, and compares the tables with those that this commit's installer writes. A step that a guide asks for in prose is in `follow_guide` of `upgrade.sh` |
| `breaking changes` | What the support policy counts as a break since the release that the commit follows, in the job's summary: cargo-semver-checks for the crates but `halogen-macros`, apidiff for the Go module, Roave's check for the PHP package, and the release's corpus, presence cases and streams against `contract/v1`. It leaves the plugins out. It fails the job within one major, so from `1.0.0-rc.1` on, and is a report otherwise. What the policy lets a release add is in `rust/Cargo.toml`'s `cargo-semver-checks` lints and `php/.roave-backward-compatibility-check.xml` |
| `packages` | The published crates on their `rust-version` and as `cargo package` verifies them, and `npm audit`. An ordinary night adds `cargo deny check advisories`, govulncheck and `composer audit`, which `checks` runs otherwise |
| `plugin` | A plugin generated with each Shop's console: the files that the languages share are compared, and each is built and tested |
| `browser` | `browser.yml` against every Forge with every renderer, in Chromium, with the trace. An ordinary night runs the Go and PHP Forges with React alone |
| `webkit` | A report: `browser.yml` against the same, in WebKit. An ordinary night runs the Rust Forge alone |
| `links` | A report: lychee with `lychee.toml` over the docs, the READMEs, the changelog and the community files. A dead link turns the job red and never the run |

The benchmarks of the Rust and the PHP Forge run by hand. Their READMEs have the commands, and Rust's has those that profile a case. A case added to one goes into the other under the same name. The thresholds of a comparison are in `rust/examples/demo/benches/panel/report.rs`.

### Before a test that reads the bundle

Tests embed the bundle, the stubs, the catalogs, Lucide's drawings, The Forge's catalogs and asset module, and the docs that `halogen:mcp` serves. The committed copies lag behind a change to their sources, so a local run of such a change builds them first with `npm run copies`, and puts them back with `npm run copies:restore` before the commit. `halogen-frontend` lists the copies.

### What a test may write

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

Commit the copies, `go/schema/icons.go`, `php/src/Schema/Icon.php` and `packages/core/src/contract.gen.ts` with it. Then change the types in `rust/halogen-schema`, `go/schema` and `php/src/Schema`, add the presence cases and the corpus file, and declare the file in both implementations. `npm run copies:check` fails while a copy differs. `contract/README.md` says which changes v1 allows and when the corpus is frozen again.

### The contract's suites

All three validate the same corpus and presence cases offline: Ajv 2020 in `packages/conformance/src/contract.test.ts`, `jsonschema` in `rust/halogen-schema/tests/contract.rs`, and santhosh-tekuri/jsonschema in `go/schema/contract_test.go`. Rust and Go also read each value into its type and compare what it writes back, and a failure names the JSON pointer.

A presence file gives a `ref`, a valid `document`, and a case for a field that is absent, `null` or a value. A definition that gains such a field is registered in Rust's `presence_round_trip` and Go's `presenceReader`. The suite fails on one that it doesn't know.

## Builder parity

Each file of `conformance/corpus/v1/` holds the cases that every language's builders must produce. The file's name is the declaration's key:

- **Rust:** `rust/halogen/tests/parity/declarations.rs` gives a `Built` for each case of the file, with the part that the builders made: a form, an infolist, a table, a resource, a dashboard or the widgets' data. `main.rs` compares the parts.
- **Go:** `go/halogentest/parity/` registers `"v1/<file>.json"` in its `conformance.Declarations`, a function that returns `[]conformance.Parts`.

Two files in `conformance/parity/` say what differs:

- `known-missing.json` lists `{language, file, phase}`: a file that a language doesn't build yet. The entry leaves with the change that builds it.
- `accepted.json` lists `{language, file, replace, note}`: a difference on purpose, as values at JSON pointers, with the reason.

A corpus file that a language neither builds nor lists fails the run. When a builder disagrees with the corpus, the builder is what you look at first. Add a state as a case of a file of its own or of an existing one by `contract/README.md`'s rules, and regenerate `v1.sha256` only as it allows.

`conformance/corpus/case.schema.json` describes a case: its scene, what to `click`, and what the renderer must then show, as `expect`. `npm run case:types --workspace @halogenhq/conformance` writes its TypeScript.

## HTTP cases

A case is `conformance/http/<area>/<name>.json`, in the format of `conformance/http/case.schema.json`. Write the expected values from the contract first, then run both implementations.

- **The case** has a `description`, a `persona` (a value of The Forge's `Role`, or nobody for a guest), an `env` that the application starts with, and ordered `steps`.
- **A request** has a `method` and a `path`, in which `{renderer}` stands for the ID of the renderer that drew the case's last page, and what it needs of `query`, `headers`, `from`, `ip`, the address that it comes from, `json`, `form` or a raw `body`, `files`, `inertia`, `version`, `keepsOnceProps`, `partial`, `followRedirects`, `passkey` and a `persona` of its own. `keepsOnceProps` names the once props of the case's last page, as the renderer does, and the server leaves out those that are still the same. `passkey`, `create` or `get`, has the case's one fake device answer the WebAuthn options of the step before, and puts its credential in the JSON body's `credential`.
- **A response** has a `status` and what matters of `headers`, `redirect`, `component`, `props`, `flash`, `errors` and `json`, or of `stream`, the chunks of an answer of the assistant, in order. `"$any"` matches any value, `"$absent"` a key that isn't there, `"$etc": true` allows more keys, and `{"$contains": [..]}` a list that holds an item for each of its own. `{"$capture": "token"}` keeps a header's text, or a text or a number in `json`, `props`, `flash` or a redirect's `query`, which later steps send as `{token}` in their path, headers, form and JSON body, where `"{token}"` alone is the value itself. `resetLink` and `verificationLink` keep the URL of the case's last password reset email and verification email in the same way. A `redirect` is a URL, or its `url` with the parameters of its `query` apart, as an OAuth client reads them. A `null` header is absent, and everything else matches exactly.
- **A difference on purpose** is the response's `rust`, `go` or `php`, with `replace` and a `note`.

The runners keep each persona's cookies, send the asset version of the last page, and validate every page against the contract. An Inertia `GET` therefore comes after a full visit. A request that only reads the session asserts `"headers": { "set-cookie": null }`, one that saves it `"$any"` there, and a page that leaves a toast for another `"flash": {}`.

| Runner | How |
|---|---|
| Rust | `HttpCases::read(dir)`, narrowed by `only(area)` or `except(area)`, with `acting_as_first(User::role)`, then `run(app)`. The target sets `harness = false`, and each case is a test named by its path with a database of its own. `known_missing(path)` takes a list as Go's |
| Go | `conformance.ReadHTTPCases(t, dir)` of `halogentest/conformance`, whose `RunEach(t, names, missing, open)` opens an application for each case with the case's `env`, and acts with `conformance.ActAsFirst` |
| PHP | `HttpCases::read($dir)` of `Halogen\Testing`, narrowed by `only($area)`, `except($area)` and `knownMissing($path)`, as a Pest dataset of `names()`. `run($name, app(), $persona)` finds the user of a role with `$persona`. An application starts with the case's `env($name)`, as `tests/TestCase.php` of The Forge has it |

- The Forge runs every area but `home/`, `smoke/` and `samples/`, which each Shop runs: `home/` opens panels of the test's own, which have no dashboard or refuse their user's login, `smoke/` walks each resource, and `samples/` runs the docs' samples that need a database. Rust Shop runs them in `tests/home.rs`, `tests/smoke.rs` and `tests/samples.rs`, and Go Shop in `tests/home`, `tests/smoke` and `tests/samplecases`, since its `tests/samples` holds the docs' test samples.
- `walks/` takes one resource at a time through its list, its pages and its writes, and through the refusals of the roles that its policy keeps out. `resources/posts-as-<role>.json` pins what each role sees of a post.
- A runner's `known-missing.json` lists `{case, phase}` under `missing`: a case that the backend doesn't pass yet. A listed case that passes fails the run, and so does a listed name that isn't a case.
- A resource that you add to The Forge brings its walk.

## The assistant's suites

The assistant's run, its providers and The Forge's script each have neutral data, which every backend and core read.

### Stream cases

A file of `conformance/assistant/streams/`, in the format of its `case.schema.json`, gives a run's `events`, the `chunks` that a backend writes of them as the AI SDK's UI message stream, and the `message` that core's reader builds of the chunks.

- **Rust** writes the chunks in `assistant::transcript`'s tests, **Go** in `TestARunWritesTheChunksAndKeepsTheMessageOfEachStreamCase` and **PHP** in `tests/Assistant/TranscriptTest.php`.
- **Core** reads them in `assistant-stream.test.ts`, whole, and again after losing the stream at each chunk and following it from its `start`.
- **The contract's suite** checks every chunk against `MessageChunk` and every message against the contract.

A change to what a run streams starts with its case. A chunk that the wire lacks fails all three.

### Provider cases

A directory of `conformance/assistant/providers/` holds one wire's cases: `anthropic` for the Messages API, `openai` for the Responses API and `openai-compatible` for Chat Completions. A case builds the provider from `provider`'s settings, gives it `request`, and expects it to send `sends` once for each of `answers`, which the implementation's HTTP fake gives in order. The provider then gives `events`, and fails with `error` when the case has one.

- **Rust** runs them in `assistant::providers`' tests, **Go** in `TestEachWireAnswersItsCases` of `go/assistant` and **PHP** in `tests/Assistant/ProviderTest.php`.
- **`limits.json`** holds the attempts, the idle time and the largest event that both implementations' constants must equal. An answer's event takes `padding` to pass the last.
- **A key** never shows in an error, a log or `Debug`: each wire's `key-hidden.json` holds it.

Write a case from the provider's documented wire, never from what an implementation sent.

### The script

`conformance/assistant/script.json` is The Forge's scripted provider: for each question, its steps' calls and words, where `{n/pointer}` reads the `n`-th call's output, `*` takes each item of a list, and `$each` maps a list to an object. `script.schema.json` describes it, and the contract's suite validates it and each `show-screen` input in it. Its words are English, which each Forge translates through its lang files.

- The Go Forge embeds a copy in `admin/script.json` and the PHP Forge reads one in `resources/assistant/script.json`, which `npm run copies:check` compares.
- The HTTP cases of `assistant/`, the browser's `closing()` and each scripted provider's unit tests read it. A change to a question's words, or to the questions, changes the cases that list them in the same commit.

## The development server

`conformance/dev-mcp/cases.json` holds calls of `halogen:mcp`'s tools on The Forge's seed, in the format of `cases.schema.json`. A case has a `tool`, its `arguments`, and the `answer` or the `error`, matched with `$any`, `$absent`, `$etc` and `$contains`. Its `persona` fills the argument `as` with the key of the staff member who first took that role. `halogen::testing::DevMcp`, `halogentest.NewDevMCP` and the PHP Forge's `tests/DevMcpTest.php` run them, and check every answer against the tool's output schema in `server.json` and against the contract. A policy's method is named as its language spells it, so it differs through `go.replace`. PHP's method names are in snake case, as Rust's. `php/examples/demo/tests/dev-mcp-known-missing.json` lists what PHP doesn't answer yet, each with its task.

## Programs that compile or don't

- **`tests/ui/`** holds only what the compiler must reject, run by `ui_compile_fail` in `tests/ui.rs`. Each case's `.stderr` is the compiler's wording on the toolchain of `rust/rust-toolchain.toml` and the committed lock file.
- **`tests/compiles/`** holds what must be accepted, as modules of one crate. A program that compiles is an ordinary test there, beside the assertion on what it built.
- A macro's unit test checks the error that a declaration reports, never the emitted tokens.
- Shop's `tests/compile_fail/` holds the rejected samples of the docs.
- Go's counterpart is the joined error that the panel's `Register` returns.

## Renderers

- `halogen::testing::assert_renderer_conforms::<R>()`, `halogentest.AssertRendererConforms(t, renderer)` and `assertRendererConforms($renderer)` of `InteractsWithPanels` check a renderer's embedded bundle: its files, the schema version, a chunk for each page, the shared modules and the stubs.
- The suites of `@halogenhq/conformance` run every scenario in each renderer. A behaviour that a user sees goes there, written once. [references/renderer-scenarios.md](references/renderer-scenarios.md) lists the suites, the helpers and the rules.
- `runPluginElements`, from `@halogenhq/conformance/plugin`, does the same for a plugin's custom elements. `frontend` runs the Redirects plugin's cases on the packed packages, and `nightly.yml` the generated plugin's.
- A panel's neutral tests use the fixture renderers: `rust/halogen/tests/support/renderer/` and `halogentest.NewFixtureRenderer()`.
- A renderer's own Vitest tests hold what its framework alone does: a hook, a store, a chunk, a count of renders or a class name. `halogen-frontend` describes their setup.
- Query by role, label and text. Use a `data-halogen-*` hook only to test the hook.
- Wait for lazy chunks before you query: `vi.dynamicImportSettled()` in `act`.

`packages/core/src/tokens.test.ts` holds the tokens to their contrast and target sizes in both themes and densities (D45). When it fails, fix the token.

## Feature tests in The Forge

Each Forge has a test crate or package per area of the magazine. The [coverage map](../../../examples/forge/coverage-map.md) says where the magazine uses each feature, with its shared cases and browser scenarios. Search the Forge's tests for a method or a test helper to see it used. A change that adds, moves or removes a feature updates the map.

| Rust areas in `rust/examples/demo/tests/` | What they hold |
|---|---|
| `posts`, `comments`, `taxonomy`, `media` | The newsroom: forms, lists, actions, bulk runs, saved views, uploads, exports, imports, discussions, collaboration, the trash |
| `events`, `audience` | Meetups with their agenda, slides and venues; subscribers and issues |
| `staff`, `portal`, `activity` | People and their access, the contributors' panel, the log |
| `assistant` | The assistant's runs, approvals and guards, over a scripted provider |
| `tenancy` | The two titles: membership, isolation, ownership |
| `panel`, `pages` | The shell, security, localisation, plugins, the settings, the dashboards |
| `keys` | A publisher of its own whose models have UUID keys and no `updated_at`, with its cache, workflows and batches in the database |
| `generate.rs`, `conformance.rs` | `make:halogen-resource` on real tables, and the HTTP cases |

Most areas have an `api.rs` and an `mcp.rs` for what the HTTP API and the MCP server reach of them. Each includes `tests/support/mod.rs`, with `forge()`, `anvil()`, `staff(role)`, the `Masthead` of every role, `draft`, `new_post` and the query counter `Queries`.

The Go Forge's areas are packages under `go/examples/demo/tests/`: `posts`, `comments`, `events`, `audience`, `staff`, `tenancy`, `panel`, `plugins`, `keys` and `console`, beside `conformance`. The package `tests` starts The Forge on its seed with `tests.New(t)`, and gives `tests.Forge`, `tests.Staff(t, ctx, role)`, the browsers `tests.As(t, client, role)` and `tests.AsUser`, which act past the second factor, and `tests.Hire`.

### The context

- **Tenants.** Staff reach `/admin/forge`, so a request starts with `app.halogen().tenant(&forge)`. The login, the second factor and the profile stay under `/admin`.
- **The other panel** is `panel::<Write>()`, before the tenant.
- **Who acts.** `acting_as_past_challenge(&user)` signs a user in with a passed second factor, which the admin panel asks of admins and editors. `acting_as` alone has no session of its own.
- **Outside a request,** `app.halogen::<User>().tenant(&forge).scope(async || ..)` gives resource methods and URLs their panel and tenant. The row helpers and the workflow runner enter it themselves.
- **Records.** An owned record gets its publication explicitly, or recycles it through the factory: a factory that makes another title leaves the list empty.
- **Time.** Freeze it for a throttle, a window or a code, and set the panel's and the viewer's zones.
- **The seed** is deterministic and serves the HTTP cases and the browser. A feature test makes its own records and searches for names that chance can't match.

### The database

`DATABASE_URL` names a server on which each test gets a database of its own, or a SQLite file. In Rust, MySQL and MariaDB take `--no-default-features --features mysql`, and SQLite `--no-default-features --features sqlite` and a URL that ends in `?mode=rwc`. The Go Forge's tests run on SQLite in memory unless `DATABASE_URL` names a server. The Forges' READMEs have the commands.

- SQLite runs one test thread on Rust (U31).
- The posts' full-text search tests skip MySQL and MariaDB, whose index reads committed rows alone (U49).
- Engines differ in `NULL`'s order, accents and case (D41). Test a list's order on each kind that the query branches on.

### Requests and assertions

Start from typed requests, and name a field by its column:

```rust
app.halogen()
    .tenant(&forge)
    .store::<PostResource>(FormData::new().set(Post::title, "Hello"))
    .acting_as_past_challenge(&admin)
    .follow_redirects()
    .await
    .assert_halogen()
    .assert_notified(Status::Success, "Post created");
```

- **Names.** A field in a list, a block or a relationship is a `FieldPath`, an entry that isn't a column an `EntryName`. Filters, computed columns, saved views and toast actions go by the name that declares them.
- **The prelude** brings the traits that the tests call and `FormData`. Every other type comes from `halogen::testing`.
- **An edit** starts from the page's `submitted()`, which carries the record's version, with the fields that the test changes.
- **Check in this order:** the status, the component, the URL, then the props. A missing prop can mean an error page, and a `404` another title's record.
- **`assert_halogen`** reads a full visit, `assert_halogen_partial_reload` a partial one. `load_table()` fetches a `lazy_loaded` list, and `reload_only` any prop.
- **JSON endpoints.** `action_modal` and `footer_action_modal` answer JSON, which `assert_action_modal()` reads. So do the options, the uploads and the form states.
- **An Inertia request by hand** sends `app.halogen::<User>().asset_version().await`, or earns a 409.
- **Precognition.** `precognitive()` and `precognitive_only(columns)` validate without a write. Read them with `assert_successful_precognition()` and `assert_precognition_invalid([Post::title])`.
- **Uploads.** `upload`, `edit_upload`, `action_upload`, `page_upload` and `record_page_upload` send a fake image to faked storage. `assert_upload_token()` gives the token, which belongs to that session's cookies.
- **Refusals.** Test the role that may and the role that may not. `assert_halogen_invalid([..])` reads a `422`, and an Inertia submission takes `submitted_from(page)`.
- **Contract checks.** The kit validates every page, flash and JSON response that a test reads against the contract.

Go's counterparts start at `halogentest.ResourceAt(url)`, whose `Store` and `Update` send a form and whose `SubmittedFrom` carries a page's version, and at the readers: `ReadFormPage`, `ReadList`, `ReadRelationManager`, `ReadInfolist` and `ReadPage[P]`. `ReadList` and `ReadRelationManager` share their assertions on records, cells and row actions.

### Tenants and stores

- `assert_tenant_isolation` walks a resource with another title's record: its pages, its writes, its options, its exports and its search. `assert_tenant_owns` creates with a forged owner and foreign relations. A resource with a tenant column has both. Go's are `AssertTenantIsolation` and its kin.
- A shared resource's opt-out is a row of the coverage map.
- `assert_store_conforms` with `StoreFixtures`, and Go's `AssertStoreConforms`, check a record store's contract.

### Queued work and fakes

Run the job as the worker would, rather than the code inside it:

- **An export** queues its plan first. Run it with `app.job(queue.queued_export_plan::<R, _>())`, then read the batch with `assert_export_queued`, its jobs and callback with `queued_export`, and the job that the callback queues with `queued_export_finish`.
- **A queued action** gives its jobs and its callback from `queued_run`, `queued_page_run` or `queued_relation_manager_run`, and the job that the callback queues from `queued_run_finish`, over the panel's notification model, whose derive writes them.
- **An import** runs with `app.run_import_workflow::<R>(user, import)`.
- **Access that changes** between the dispatch and the run is the case worth testing: change the role or the membership between the two steps. A plan that loses its access sends **Export failed** and deletes its frozen keys.
- **The fakes' assertions** are verb-phrase traits, such as `AssertsQueuedActions`, `AssertsQueuedExports`, `AssertsHalogenBroadcasts` and `AssertsDatabaseNotifications`. Add to them by the same pattern.
- **Events and the log** have `assert_write_event`, `assert_security_event`, and `assert_activity_logged` on the test panel.
- **Parties with keys.** `FakeAuthenticator` answers passkeys and `FakeIdentityProvider` signs identity assertions, behind the `testing` feature.
- **A plugin's own tests** show the test kit's `FixtureNotification`, or Go's `FixtureNotifications()`, which keep any user's notifications. They queue no run: a test of the run derives `halogen::DatabaseNotificationStore` over a model of its users, and Go's gives its user an `ID` field.

### The assistant and its screens

A test replaces the provider with a script, so it sends no request and needs no key. A step that the script doesn't answer fails the test.

- **Rust.** `app.fake_assistant().script([..])` takes a `Reply` for each step: `text`, `call`, `calls`, `step`, `failure`, with `usage` and `held`. `app.halogen().tenant(&forge).assistant(&user)` holds one conversation through the panel's routes: `share_record`, `share_list`, `share_selection` and `share_form` attach context, `send`, `approve`, `decline`, `stop` and `follow` read each stream to its end, and the answer asserts `assert_status`, `assert_text`, `assert_tool_called`, `assert_tool_error`, `assert_proposed` and `assert_nothing_proposed`. The fake's `assert_sent` and `assert_not_prompted(text)` read what reached the provider. `app.halogen().tenant(&forge).resolve_screen(&user, json!({..})).await` resolves a screen for one viewer with no conversation, and asserts `assert_resolved()` or `assert_fault(path, message)`.
- **Go.** The same, in Go's spelling. `halogentest.FakeAssistant(t, client).Script(..)` takes `TextReply`, `CallReply`, `CallsReply`, `StepReply` and `FailureReply`, with `Usage` and `Held`, and asserts `AssertSent` and `AssertNotPrompted(text)`. `halogentest.NewAssistant(t, client, "/admin/forge", user)` shares with `ShareRecord`, `ShareList`, `ShareSelection` and `ShareForm`, then `Send`, `Approve`, `Decline`, `Stop` and `Follow`, and its answer asserts `AssertStatus`, `AssertText`, `AssertToolCalled`, `AssertToolError`, `AssertProposed` and `AssertNothingProposed`. `halogentest.ResolveScreen(t, ctx, panel, tenant, user, screen)` is Rust's `resolve_screen`, with `AssertResolved`, `AssertFault` and `AssertScreen`.
- **PHP.** `$this->fakeAssistant(..)` takes `Reply::text`, `call`, `andCall` and `failure`, with `usage` and `during`, and asserts `assertPrompted` and `assertNotPrompted`. `$this->panel('admin', $forge)->assistant()` is the conversation of the user who is logged in, in PHP's spelling of the same methods.
- **A model that obeys an attacker.** A guard's test scripts the call that a hostile record asks for, and asserts the proposal and the rows that stay, as `tests/assistant/approvals.rs` does with a comment that orders a delete.
- **What reaches the provider.** A field that `fn ai` keeps out is asserted with `assert_not_prompted`, over a tool's result, a shared record and a shared form.

### The stack of a debug build

A test and a server's worker thread each have 2 MiB of stack, and a panel's request nests the framework's and the panel's middlewares on it. A debug build keeps room in each of them for every future it awaits, so:

- **A middleware, a handler and the generated code** hold a large future by pointer, with `halogen::macro_support::boxed`: the user that a middleware reads, the page that a handler builds, a write, an event.
- **A dispatch** goes through `halogen::macro_support::enqueue`, which gives a job that the `sync` queue runs inline a task of its own.
- **To measure an overflow,** lower `RUST_MIN_STACK`. Raising it hides one.

## Before you finish

- The test fails without the change.
- The denied role, the other tenant and the invalid input each have a case.
- A builder state that you add has its corpus case and both parity declarations, or a `known-missing` entry with its phase.
- A change to the assistant's stream or a provider's wire has its case in `conformance/assistant/`.
- Stop only the processes you started, and drop the databases you made. Never use port 8000 or the `laravel` database.
- A change to what a browser shows in the Go or the PHP Forge alone runs `nightly.yml` on its branch, since a pull request starts the Rust Forge. Add `-f full=true` for Vue, Svelte or WebKit.
