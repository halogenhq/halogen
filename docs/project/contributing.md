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

Prepare a Halogen contribution with the repository’s checks, generated assets and documentation in the same change.

Before you start: send vulnerability reports through [Reporting a vulnerability](security-policy.md), using the private reporting channel.

## Find the code you need

[The repository](https://github.com/halogenhq/halogen) has a Cargo workspace and an npm workspace:

| Path | Responsibility |
|---|---|
| `crates/halogen` | Builders, handlers, middleware, commands and the `Renderer` trait |
| `crates/halogen-schema` | Schema and page-props types, including TypeScript generation |
| `crates/halogen-macros` | Resource and component macros |
| `crates/halogen-react` | The `React` renderer type, templates in `stubs/` and committed bundle in `dist/` |
| `packages/core` | Framework-free types, logic, registry, custom-element contracts and styles |
| `packages/react` | Renderer components, pages, layouts and hooks |
| `packages/conformance` | Renderer suites, schema corpus and custom-element fixtures |
| `examples/demo` | The Forge: feature tests, browser scenarios and benchmarks |
| `examples/shop` | Shop: the tutorial application and compiled documentation samples |
| `docs` | User documentation |
| `roadmap` | Phase specifications and design decisions |

Keep framework names and dependencies inside their renderer, including in comments, templates and tests. Shared frontend logic belongs in core. The root neutrality check enforces that boundary.

## Run the Rust checks

Use a PostgreSQL database dedicated to your checkout. Tests use `DATABASE_URL` and create separate databases through `refresh_database()`:

```shell
createdb -h 127.0.0.1 halogen_contributor
export DATABASE_URL=postgres://127.0.0.1/halogen_contributor
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS='-D warnings' cargo doc --no-deps -p halogen -p halogen-schema \
    -p halogen-macros --features laravel-rust/database-postgres
```

Adapt the connection credentials to your server. After the run, use `dropdb -h 127.0.0.1 halogen_contributor` and remove test copies left by interrupted runs.

A check of `halogen` alone needs a driver, such as `--features laravel-rust/database-postgres`. The crate enables the framework’s `database` feature; applications supply the driver. CI checks this boundary and checks that `halogen` has no renderer dependency. Package tests use a fixture renderer; `cargo test -p halogen-react` checks the embedded bundle and templates.

Run compile-fail tests with `cargo test -p halogen -p halogen-macros --test ui`. Review diagnostics before accepting snapshots with `TRYBUILD=overwrite`. Use the committed lock file and CI’s pinned toolchain for those snapshots.

CI checks the minimum Rust version and tests the minimum compatible Laravel for Rust release, its latest compatible release and its `0.x` branch. The Forge’s [test instructions](https://github.com/halogenhq/halogen/blob/main/examples/demo/README.md#running-the-tests) cover MySQL, MariaDB and SQLite alongside PostgreSQL.

## Run the frontend checks

Use `.node-version` and install all workspaces from the root lock file:

```shell
npm ci
npm run check
npm run types:check
npm test
npm run build
```

The check command runs the neutrality gate, formatting and linting. Renderer checks also cover catalog strings, bundle contents, dependency remnants, registry primitives and arbitrary CSS values. Browser tests use Playwright’s locator rules.

Vitest runs core’s logic tests without a UI framework. Renderer conformance tests mount the schema corpus and custom-element fixtures and check console output and accessibility.

For bundle development, `npm --prefix packages/react run watch` rebuilds on file changes. With `APP_DEBUG` enabled, The Forge reads that bundle from `dist/` without recompiling Rust. Check gzip budgets with `npm --prefix packages/react run size`.

## Review generated files

Keep generated output with the source that determines it:

| Command or test | Output to review |
|---|---|
| `cargo test -p halogen-schema` | `packages/core/src/schema.gen.ts` |
| `cargo test -p halogen --test corpus` | `packages/conformance/corpus` |
| The demo’s `assert_schema_snapshot` tests | `examples/demo/tests/snapshots` |
| `npm run build` | Frontend libraries and `crates/halogen-react/dist` |
| `npm --prefix examples/demo run build:theme` | `examples/demo/public/build/halogen/theme.css` |
| `npm --prefix examples/demo run build:halogen` | The demo asset module under `examples/demo/public/build` |

Generation tests can write stale output and fail for review. Frozen corpus files are immutable; put additional cases in separate files with their checksums. [The schema contract](versions.md#the-schema) describes that boundary.

Changes to core or the renderer require a rebuilt renderer bundle and demo theme. Changes to the demo asset module’s inputs require rebuilding that module. CI rejects output that differs from its build.

## Exercise the feature in The Forge

Place the feature where the magazine needs it, and describe that placement in its [coverage map](https://github.com/halogenhq/halogen/blob/main/examples/demo/README.md). Update the map when a feature’s placement changes. Record a missing capability in its owning phase or, without an owning phase, in the backlog.

Keep framework code, demo usage and tests together. Put HTTP feature tests in the demo’s relevant domain area and unit tests beside pure logic. An async feature also needs a fake-based assertion in `halogen::testing`.

Run `migrate:fresh --seed` on your dedicated database and serve the demo on a free port from 8001 upward. Its deterministic seed supplies the browser scenarios. [Test in a browser](../testing/browser-tests.md) describes those tests and their screenshot baselines.

For performance work, run `cargo bench -p halogen-demo --bench panel`; `BENCH_ROWS` selects the dataset sizes. CI rejects extra queries and growth over 5% in payload or bundle size. Heap growth must exceed both 25% and 256 KiB to fail; median latency growth must exceed both 30% and 5 ms. The `accept-bench-regression` label accepts an intentional cost. See [Performance](../core-concepts/performance.md).

## Write the docs

Read `.agents/skills/writing-halogen-docs/SKILL.md`, its outline and its Shop catalog. Rewrite each affected page from start to finish as one text describing the current code. Keep history in the changelog and upgrade guides.

Samples use Shop’s store domain. Extend Shop when a sample needs missing data, the tutorial requires the feature, or a preview needs a running implementation. Each sample can declare its own resource, page or action over existing Shop models.

Attach each page through `examples/shop/src/docs/<section>.rs`. Choose the fence for the kind of sample:

| Sample | Rust fence |
|---|---|
| Application code | `rust,standalone_crate` |
| Test importing from `app::` | `rust,no_run,test_harness` |
| Code the compiler rejects | `rust,compile_fail,standalone_crate` |
| An API specified by an unfinished phase | `rust,ignore`, with the phase in `roadmap` front matter |

Application samples referring to Shop through `crate::` start with hidden `# use app::*;`. Samples declaring only items end with hidden `# fn main() {}`. Show the reader’s required imports and put file titles in braces: `rust,standalone_crate {title="src/admin/resources/products.rs"}`.

Run the relevant section or page’s doctests, then the structure check:

```shell
cargo test -p halogen-shop --doc forms::
cargo test -p halogen-shop --doc forms::TextInput
cargo test -p halogen --test docs
```

The structure check validates navigation, front matter, links, anchors, fence attributes, page attachments and rejected words. Ignored samples need an unfinished phase in `roadmap/README.md`.

## Follow the conventions

Use Filament 6 names in Rust form: constructors are `new`, columns are typed, and actions are types. Predicates start with `is_`, `has_`, `can_` or `should_`; opt-outs start with `without_`.

Schema and page props use camelCase. Record attributes keep column names; query strings use snake_case. Format Rust at 120 columns and documentation samples at 90. Comments explain non-obvious reasons. Delete superseded code and dependencies; before 1.0, renames have no compatibility aliases.

Use documented framework APIs. Keep each commit to one logical change and use an imperative subject. [`AGENTS.md`](https://github.com/halogenhq/halogen/blob/main/AGENTS.md) and the [design decisions](https://github.com/halogenhq/halogen/blob/main/roadmap/decisions.md) hold the full conventions.

## See also

- Reference: [Reporting a vulnerability](security-policy.md)
- Reference: [The renderer contract](../extending/renderer-contract.md)
- Concept: [Shop and The Forge](../getting-started/example-apps.md)
- Reference: [Version support](versions.md)
