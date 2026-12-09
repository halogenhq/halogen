---
title: Contributing
description: Set up the repository, check a change, and follow the code and documentation conventions.
type: how-to
related:
  - project/security-policy
  - project/versions
  - extending/renderer-contract
  - getting-started/example-apps
---

Prepare a Halogen change by running the repository's checks and following its code and documentation conventions.

Before you start: report security vulnerabilities through [Reporting a vulnerability](security-policy.md), outside public issues and pull requests.

## Find the code you need

[The repository](https://github.com/halogenhq/halogen) contains a Cargo workspace and an npm workspace:

| Path | Holds |
|---|---|
| `crates/halogen` | Panel builders, handlers, middleware, commands and the `Renderer` trait |
| `crates/halogen-schema` | Schema and page-props types, with TypeScript generation |
| `crates/halogen-macros` | Resource and component macros |
| `crates/halogen-react` | The `React` renderer type, generator templates in `stubs/`, and the committed bundle in `dist/` |
| `packages/core` | Framework-free types, logic, registry, custom-element contracts, tokens and CSS patterns |
| `packages/react` | Renderer components, pages, layouts and hooks |
| `packages/conformance` | Renderer suites, schema corpus and custom-element fixtures |
| `examples/demo` | The Forge, where feature tests, browser scenarios and benchmarks run |
| `examples/shop` | Shop, which compiles the documentation samples |
| `docs` | The documentation |
| `roadmap` | Phase specifications and design decisions |

A UI framework belongs to its renderer. The neutral crates and packages never name a framework in code, comments, templates or tests. Put shared logic in core and React components in the renderer.

## Run the Rust checks

Install Rust and start a PostgreSQL server. The example apps' tests use `DATABASE_URL` and create a separate database for each test. Create a database for your run, using your local credentials:

```shell
createdb -h 127.0.0.1 halogen_contributor
export DATABASE_URL=postgres://127.0.0.1/halogen_contributor
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS='-D warnings' cargo doc --no-deps -p halogen -p halogen-schema \
    -p halogen-macros --features laravel-rust/database-postgres
```

Afterward, run `dropdb -h 127.0.0.1 halogen_contributor`. Remove any test copies left by an interrupted run. Choose a distinct database name when several checkouts share the server.

CI tests the minimum supported Laravel for Rust release, its latest release and its `0.x` branch. It also checks the Rust version declared by `rust-version`. Compile-fail snapshots use the pinned toolchain on the minimum-dependency leg.

The Forge also tests MySQL, MariaDB and SQLite. Its [README](https://github.com/halogenhq/halogen/blob/main/examples/demo/README.md#running-the-tests) gives each engine's command. The database matrix runs feature tests and a browser smoke on its listed versions.

When checking `halogen` alone, enable a driver with `--features laravel-rust/database-postgres`. The crate enables the framework's `database` feature; the application supplies the driver. CI checks that `halogen` depends on neither a driver nor a renderer. Its tests use a fixture renderer. `cargo test -p halogen-react` checks the real renderer's bundle and templates against the renderer contract.

Run compile-fail tests with `cargo test -p halogen -p halogen-macros --test ui`. Review their diagnostics before accepting snapshots with `TRYBUILD=overwrite`, on CI's pinned toolchain and the committed lock file.

## Review generated files

Commit generated files with the code that changes them:

| Command | Output |
|---|---|
| `cargo test -p halogen-schema` | `packages/core/src/schema.gen.ts` |
| `cargo test -p halogen --test corpus` | `packages/conformance/corpus` |
| The demo's `assert_schema_snapshot` tests | `examples/demo/tests/snapshots` |
| `npm run build` | Core and conformance libraries, and `crates/halogen-react/dist` |
| `npm --prefix examples/demo run build:theme` | `examples/demo/public/build/halogen/theme.css` |
| `npm --prefix examples/demo run build:halogen` | The demo's asset module under `examples/demo/public/build` |

A generation test rewrites stale output and fails so you can review the diff. A frozen corpus file is immutable: add cases in a separate file with its checksum. See [The schema contract](versions.md#the-schema).

## Run the frontend checks

Use the Node version in `.node-version`. Install all npm workspaces from the root lock file:

```shell
npm ci
npm run check
npm run types:check
npm test
npm run build
```

`npm run check` runs the neutrality gate and each workspace's formatter and linter checks. The renderer also checks catalog strings, bundle contents, dependency remnants, unedited registry primitives and arbitrary CSS values. Browser scenarios use Playwright's locator lint rules.

`npm test` runs the Vitest suites. Core's tests need no DOM or UI framework. The renderer tests the schema corpus and custom elements, checking for unknown components, console errors and accessibility violations.

After changing core or the renderer, rebuild and commit the renderer bundle and demo theme. Rebuild the demo asset module when its inputs change. CI rejects stale outputs. `npm --prefix packages/react run size` checks gzip budgets.

During frontend development, `npm --prefix packages/react run watch` rebuilds the bundle as files change. With `APP_DEBUG` enabled, The Forge serves it from `dist/` without a Rust rebuild.

## Exercise the feature in The Forge

Place features where the magazine needs them. Its [coverage map](https://github.com/halogenhq/halogen/blob/main/examples/demo/README.md) explains each placement. Update the map when a change adds, moves or removes a feature. Record a missing capability in its owning phase, or in the backlog when no phase owns it.

Keep the framework change, demo usage and tests together. HTTP feature tests belong in the demo's relevant domain area; pure logic gets unit tests. Async features also provide fake-based assertions in `halogen::testing`.

Run `migrate:fresh --seed` against your own database, then serve The Forge on a free port from 8001 upward. Its deterministic seed supports every browser scenario. See [Test in a browser](../testing/browser-tests.md) for scenarios and screenshot baselines.

For performance changes, run `cargo bench -p halogen-demo --bench panel`. `BENCH_ROWS` selects the scales. CI compares each engine's report with its baseline: extra queries fail, as do payload or bundle growth over 5%, heap growth over 25%, or median latency growth over 30%. Heap growth must also exceed 256 KiB, and latency growth must exceed 5 ms. The `accept-bench-regression` label accepts an intentional cost. See [Performance](../core-concepts/performance.md).

## Write the docs

Read `.agents/skills/writing-halogen-docs/SKILL.md`, its outline and its Shop catalog before changing a page. The Markdown in `docs/` serves both people and coding agents through the site, `llms.txt` and per-page Markdown.

Rewrite each changed page as a coherent whole. Use present tense; keep history in the changelog and upgrade guides. Samples use Shop's products, categories, orders, customers and users. Extend Shop only when a sample needs data it lacks or the tutorial requires the feature.

Every page is attached in `examples/shop/src/docs/<section>.rs`. Its Rust fences tell rustdoc how to compile each sample:

| Sample | Fence |
|---|---|
| Application code | `rust,standalone_crate` |
| A test importing from `app::` | `rust,no_run,test_harness` |
| Code the compiler rejects | `rust,compile_fail,standalone_crate` |
| An API from an unfinished phase, listed in the page's `roadmap` front matter | `rust,ignore` |

Application samples use a hidden `# use app::*;` when they refer to Shop through `crate::`. Add a hidden `# fn main() {}` when the sample only declares items. Show the imports a reader needs. Put file titles in braces, as `rust,standalone_crate {title="src/admin/resources/products.rs"}`.

Run the affected samples and the documentation check:

```shell
cargo test -p halogen-shop --doc forms::
cargo test -p halogen-shop --doc forms::TextInput
cargo test -p halogen --test docs
```

The docs check verifies navigation, front matter, links, anchors, fences, page attachments and rejected words. Ignored samples require an unfinished phase in `roadmap/README.md`.

## Follow the conventions

- Use Filament 6 names for shared concepts, in Rust form: `TextInput::new(Product::name)` and `hidden_on(Operation::Edit)`. Actions are types. Predicates start with `is_`, `has_`, `can_` or `should_`; opt-outs start with `without_`.
- Schema and props use camelCase. Record attributes keep column names. Query strings use snake_case.
- Format Rust at 120 columns, and documentation samples at 90. Comment only on non-obvious reasons. Delete superseded code and dependencies. Before 1.0, renames leave no compatibility aliases.
- Use documented framework APIs, never hidden or `__`-prefixed items.
- Keep each commit to one logical change, with an imperative subject.

[`AGENTS.md`](https://github.com/halogenhq/halogen/blob/main/AGENTS.md) and [the decisions](https://github.com/halogenhq/halogen/blob/main/roadmap/decisions.md) record the repository's conventions.

## See also

- Reference: [Reporting a vulnerability](security-policy.md)
- Reference: [The renderer contract](../extending/renderer-contract.md)
- Concept: [Shop and The Forge](../getting-started/example-apps.md)
- Reference: [Version support](versions.md)
