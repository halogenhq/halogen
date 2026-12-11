---
title: Contributing
description: Set up the repository, check a change, follow the code and documentation conventions, and release from main.
type: how-to
related:
  - shared/security-policy
  - getting-started/compatibility
  - extending/renderer-integration
  - getting-started/example-apps
---

Prepare a Halogen contribution with the repository’s checks, its generated files and its documentation in the same change, and leave the frontend’s build output and the backends’ copies of shared files to CI.

Before you start: send vulnerability reports through [Reporting a vulnerability](../../shared/security-policy.md), using the private reporting channel.

## Find the code you need

[The repository](https://github.com/halogenhq/halogen) keeps one root per toolchain. `rust/` holds the Cargo workspace, with its `Cargo.toml`, `Cargo.lock`, `rustfmt.toml` and `deny.toml`, its crates and its example applications. The npm workspace sits at the repository's root. Beside them, `contract/` describes the wire between a backend and a renderer, and `conformance/` holds the test data that every backend and renderer runs, whatever its language:

| Path | Responsibility |
|---|---|
| `contract/v1` | The JSON Schema files of the schema, the page props, the records, the flash, the errors, the query string, uploads and broadcasts |
| `conformance/corpus` | The frozen schema corpus, which every renderer draws |
| `conformance/contract`, `conformance/vectors` | The contract’s presence cases, and the expression and field-state cases that each evaluator agrees on |
| `conformance/parity` | Builder parity: the corpus files that each language’s builders reproduce, and the cases a language doesn’t build yet |
| `conformance/http` | HTTP cases that each language’s Forge answers the same, and Shop’s smoke cases in `smoke/` |
| `conformance/browser` | The browser suite: Playwright scenarios, accessibility and screenshot checks against a running Forge |
| `rust/halogen` | Builders, handlers, middleware, commands, the test kit and the `Renderer` trait |
| `rust/halogen-schema` | Schema and page-props types, tested against the contract |
| `rust/halogen-macros` | Resource and component macros |
| `rust/halogen-react` | The `React` renderer type, templates in `stubs/` and its copy of the bundle in `dist/`, which CI builds and commits |
| `rust/examples/demo` | The Forge: feature tests, the HTTP cases’ runner, the browser suite’s server and benchmarks |
| `rust/examples/shop` | Shop: the tutorial application, compiled documentation samples and the smoke cases’ runner |
| `packages/core` | Framework-free types, logic, registry, custom-element contracts, styles and the English catalog, `lang/en.json` |
| `packages/react` | Renderer components, pages, layouts and hooks, built into its `dist/panel` |
| `packages/conformance` | Renderer suites over the schema corpus and the custom-element fixtures |
| `docs` | User documentation |
| `roadmap` | Phase specifications and design decisions |

Keep framework names and dependencies inside their renderer, including in comments, templates, test data and tests. Shared frontend logic belongs in core. The root neutrality check enforces that boundary.

## Run the Rust checks

Run Cargo from `rust/`, where the workspace's manifest lives. Use a PostgreSQL database dedicated to your checkout: tests read `DATABASE_URL` and create databases of their own through `refresh_database()`. Install cargo-machete once, which refuses a crate's unused dependencies:

```shell
cargo install cargo-machete --locked
createdb -h 127.0.0.1 halogen_contributor
export DATABASE_URL=postgres://127.0.0.1/halogen_contributor
cd rust
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo machete
cargo test --workspace
RUSTDOCFLAGS='-D warnings' cargo doc --no-deps -p halogen -p halogen-schema \
    -p halogen-macros --features laravel-rust/database-postgres
```

Adapt the connection’s credentials to your server. After the run, drop the database with `dropdb -h 127.0.0.1 halogen_contributor`, along with the test copies that an interrupted run leaves.

A check of `halogen` alone needs a driver, such as `--features laravel-rust/database-postgres`: the crate enables the framework’s `database` feature, and the application supplies the driver. CI checks that boundary, and that `halogen` depends on no renderer. Package tests use a fixture renderer; `cargo test -p halogen-react` checks the embedded bundle and the templates.

The workspace’s tests include the conformance suites that Rust runs. `cargo test -p halogen-schema --test contract` validates and round-trips the contract’s presence cases and the corpus. `cargo test -p halogen --test parity` builds every declaration of builder parity and compares it with its frozen corpus file. `cargo test -p halogen-demo --test conformance` runs each HTTP case against The Forge’s seed, acting as the case’s persona, and `cargo test -p halogen-shop --test smoke` runs Shop’s smoke cases. Each runner fails when a case file has no test.

Run the compile-fail tests with `cargo test -p halogen -p halogen-macros --test ui`. Review the diagnostics before you accept their snapshots with `TRYBUILD=overwrite`, on the committed lock file and CI’s pinned toolchain.

CI runs the Rust jobs in `rust/`. It checks the minimum Rust version and tests the oldest compatible Laravel for Rust release, its latest compatible release and its `0.x` branch. The Forge’s [test instructions](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/README.md#running-the-tests) cover MySQL, MariaDB and SQLite beside PostgreSQL.

## Run the frontend checks

Use `.node-version` and install every workspace from the root lock file. Run these commands at the repository's root:

```shell
npm ci
npm run build
npm run check
npm run types:check
npm test
```

The build comes first, since the renderer’s checks read what it writes. The check command runs the neutrality gate, then Knip, which refuses an npm package’s unused files, exports and dependencies, then regenerates the props types of The Forge’s and Shop’s components from their `.schema.json` files and fails on a difference, then runs each workspace’s formatting and linting. The renderer’s checks also cover catalog strings, the bundle’s contents, dependency remnants, registry primitives and arbitrary CSS values, and the browser suite’s lint holds its scenarios to Playwright’s locator rules.

Vitest runs core’s logic tests without a UI framework. The renderer’s conformance tests mount the schema corpus and the custom-element fixtures, and check the console and accessibility.

For bundle work, `npm --prefix packages/react run watch` rebuilds into `rust/halogen-react/dist` as files change, and The Forge with `APP_DEBUG` on reads that bundle from disk without compiling Rust again. Check the gzip budgets with `npm --prefix packages/react run size`.

## Leave the build output to CI

The repository keeps the frontend’s build output, so that a clone builds with no Node and the `halogen-react` crate carries its bundle. A published crate carries only the files under its own directory, so the crates hold copies of the bundle, the catalog and the contract, which CI writes from their sources:

| Command | Output |
|---|---|
| `npm run build` | `packages/react/dist/panel`, the panel’s bundle, and the libraries of core, the renderer and conformance, which git ignores |
| `rm -rf rust/halogen-react/dist && cp -R packages/react/dist/panel rust/halogen-react/dist` | The bundle that `halogen-react` embeds |
| `cp packages/core/lang/en.json rust/halogen/resources/lang/en.json` | The catalog that `halogen` embeds |
| `npm --prefix rust/examples/demo run build:theme` | The Forge’s theme, `rust/examples/demo/public/build/halogen/theme.css` |
| `npm --prefix rust/examples/demo run build:halogen` | The Forge’s asset module under `rust/examples/demo/public/build` |

Run them to try a change to core, the renderer or The Forge’s frontend, then put their output back before you commit:

```shell
git restore --source=HEAD --staged --worktree -- rust/halogen-react/dist rust/halogen/resources/lang/en.json rust/examples/demo/public/build
git clean -fdq -- rust/halogen-react/dist rust/examples/demo/public/build
```

The contract’s copy is the exception: a change to `contract/v1` copies it into `rust/halogen-schema/contract/v1` in the same commit, and CI fails when the two differ.

A pull request holds sources alone. Its CI builds the frontend from them once, copies the bundle and the catalog into the crates, and runs the Rust, database and browser jobs against that build. After the merge, the `build` workflow builds the output on `main`, checks every copy against its source and commits the output as `github-actions[bot]`.

## Review generated files

Commit the files that tests generate with the source that determines them. Run the Cargo commands from `rust/`:

| Command or test | Output to review |
|---|---|
| `npm run contract:types --workspace @halogenhq/core`, which `npm run check` runs | `packages/core/src/contract.gen.ts`, generated from `contract/v1` |
| `npm run props:types` | The `.schema.d.ts` beside each of The Forge’s and Shop’s components |
| The demo’s `assert_schema_snapshot` tests | `rust/examples/demo/tests/snapshots` |
| `npx playwright test --project=react visual --update-snapshots` in `conformance/browser` | The screenshot baselines |

A generation test writes stale output again and fails, for you to review. The corpus in `conformance/corpus` is frozen: its files never change, and builder parity holds each language’s builders to them. Put further cases in files of their own, with their checksums, and map each to its declaration in `conformance/parity/cases.json`. [The schema contract](../getting-started/compatibility.md#the-schema) describes that boundary. Look at every screenshot that a run writes again, beside its committed version, before you commit it.

## Exercise the feature in The Forge

Place the feature where the magazine needs it, and describe that placement in its [coverage map](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/README.md). Update the map when a feature’s placement changes. Record a missing capability in the phase that owns it or, without one, in the backlog.

Keep framework code, its use in the demo and its tests together. What every language’s panel must answer the same is an HTTP case in `conformance/http`, which names a persona of The Forge’s `Role` and states the expected status, page, props, flash and errors from the contract and Halogen’s rules; add its test to The Forge’s `tests/conformance.rs`. What only Rust shows goes in an HTTP feature test in the demo’s domain area that the feature belongs to, and pure logic gets unit tests beside it. An async feature also needs a fake-based assertion in `halogen::testing`.

Run `migrate:fresh --seed` on your dedicated database and serve the demo on a free port from 8001 upward. Its deterministic seed supplies the HTTP cases and the browser scenarios. [Test in a browser](../testing/browser-tests.md) describes those tests and their screenshot baselines.

For performance work, run `cargo bench -p halogen-demo --bench panel` from `rust/`; `BENCH_ROWS` chooses the dataset sizes. CI rejects extra queries and growth over 5% in payload or bundle size. Heap growth must exceed both 25% and 256 KiB to fail, and median latency growth both 30% and 5 ms. The `accept-bench-regression` label accepts a cost that a change means to add. See [Performance](../concepts/performance.md).

## Write the docs

Read `.agents/skills/writing-halogen-docs/SKILL.md`, its outline and its Shop catalog. Rewrite each affected page from start to finish as one text that describes the current code, and keep history in the changelog and the upgrade guides.

Samples use Shop’s store domain. Extend Shop when a sample needs data it lacks, the tutorial requires the feature, or a preview needs a running implementation. A sample may declare its own resource, page or action over Shop’s models.

Attach each page through `rust/examples/shop/src/docs/<section>.rs`, and choose the fence for the kind of sample:

| Sample | Rust fence |
|---|---|
| Application code | `rust,standalone_crate` |
| Test importing from `app::` | `rust,no_run,test_harness` |
| Code the compiler rejects | `rust,compile_fail,standalone_crate` |
| An API specified by an unfinished phase | `rust,ignore`, with the phase in `roadmap` front matter |

Application samples that refer to Shop through `crate::` start with a hidden `# use app::*;`, and samples that declare only items end with a hidden `# fn main() {}`. Show the imports a reader needs, and put file titles in braces: `rust,standalone_crate {title="src/admin/resources/products.rs"}`.

Run the doctests of the section or the page, then the structure check, from `rust/`:

```shell
cargo test -p halogen-shop --doc forms::
cargo test -p halogen-shop --doc forms::TextInput
cargo test -p halogen --test docs
```

The structure check validates navigation, front matter, links, anchors, fence attributes, page attachments and rejected words. An ignored sample needs an unfinished phase in `roadmap/README.md`.

## Follow the conventions

Name a concept with the word that Halogen’s vocabulary gives it, in every language and on the wire: Filament 6’s name for a shared concept, Laravel’s for a Laravel one, in the language’s own grammar. In Rust, constructors are `new`, columns are typed and actions are types; a setting that varies offers one family of setters (`x`, `without_x`, `x_on`, `x_when`, `x_with`, `x_for`, `x_from`) and no setter takes a `bool`. Predicates start with `is_`, `has_`, `can_` or `should_`.

Schema and page props use camelCase. Record attributes keep their column names, and query strings use snake_case. Format Rust at 120 columns and documentation samples at 90. Comments explain reasons that the code doesn’t show. Delete superseded code and dependencies; before 1.0, a rename keeps no compatibility alias.

Use documented framework APIs. Keep each commit to one logical change, with an imperative subject. [`AGENTS.md`](https://github.com/halogenhq/halogen/blob/main/AGENTS.md), the [vocabulary](https://github.com/halogenhq/halogen/blob/main/.agents/skills/halogen-components/references/vocabulary.md) and the [design decisions](https://github.com/halogenhq/halogen/blob/main/roadmap/decisions.md) hold the full conventions.

## Release from main

Maintainers publish the crates and the npm packages by hand, from a commit of `main` whose build output was built from its own sources. Choose a commit after the `build` workflow’s last run on `main` finished, and check at the repository's root that its sources build its output:

```shell
gh run list --workflow build.yml --branch main --limit 1
git switch --detach <commit>
npm ci
npm run build
rm -rf rust/halogen-react/dist && cp -R packages/react/dist/panel rust/halogen-react/dist
cp packages/core/lang/en.json rust/halogen/resources/lang/en.json
npm --prefix rust/examples/demo run build:theme
npm --prefix rust/examples/demo run build:halogen
git status --porcelain -- rust/halogen-react/dist rust/halogen/resources/lang/en.json rust/examples/demo/public/build
```

The last command prints nothing for a commit that is ready. Tag and publish that commit, with the version and the [changelog](../../shared/changelog.md) entry that the release describes; [Version support](../getting-started/compatibility.md) lists what each release supports.

## See also

- Reference: [Reporting a vulnerability](../../shared/security-policy.md)
- Reference: [The renderer contract](../extending/renderer-integration.md)
- Concept: [Shop and The Forge](../getting-started/example-apps.md)
- Reference: [Version support](../getting-started/compatibility.md)
