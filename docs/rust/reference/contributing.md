---
title: Develop and check this edition
description: Find Rust code, run repository checks and review generated sources for a contribution.
type: how-to
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Prepare a Rust edition change with its domain example, tests and documentation. Read the repository’s `AGENTS.md` and applicable area skill before editing. The [shared contribution guide](../../shared/contributing.md) covers project workflow.

## Find the code you need

Cargo runs in `rust/`; npm runs at the repository root. The neutral contract and conformance data live beside both toolchains. Framework-specific frontend code belongs in the renderer; shared logic belongs in core.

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

## Run the Rust checks

Use a checkout-owned database and grant test database creation. Run formatting, clippy, unused-dependency checks, tests and rustdoc from `rust/`. A standalone `halogen` build needs a host driver feature because the crate itself selects none.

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

Contract tests validate and round-trip the corpus and presence cases. Builder parity compares declarations with frozen data. The Forge runs HTTP conformance; Shop runs smoke cases. Compile-fail snapshots require review on CI’s pinned toolchain and committed lock file. CI checks the minimum compiler and the framework’s minimum, latest compatible release and branch.

## Run the frontend checks

Install the pinned Node toolchain and root lock file. Build before static checks that inspect the bundle. Checks cover neutrality, unused code, generated component props, formatting, catalogs and selector rules. Vitest runs core logic and renderer conformance.

```shell
npm ci
npm run build
npm run check
npm run types:check
npm test
```

## Leave the build output to CI

Build locally when testing frontend changes. CI copies `packages/react/dist/panel` into `rust/halogen-react/dist` and `packages/core/lang/en.json` into the server crate. The Forge builds its own theme and asset module under `public/build`. Restore those outputs before committing; the build workflow commits them after merge.

| Command | Output |
|---|---|
| `npm run build` | `packages/react/dist/panel`, the panel’s bundle, and the libraries of core, the renderer and conformance, which git ignores |
| `rm -rf rust/halogen-react/dist && cp -R packages/react/dist/panel rust/halogen-react/dist` | The bundle that `halogen-react` embeds |
| `cp packages/core/lang/en.json rust/halogen/resources/lang/en.json` | The catalog that `halogen` embeds |
| `npm --prefix rust/examples/demo run build:theme` | The Forge’s theme, `rust/examples/demo/public/build/halogen/theme.css` |
| `npm --prefix rust/examples/demo run build:halogen` | The Forge’s asset module under `rust/examples/demo/public/build` |

```shell
git restore --source=HEAD --staged --worktree -- rust/halogen-react/dist rust/halogen/resources/lang/en.json rust/examples/demo/public/build
git clean -fdq -- rust/halogen-react/dist rust/examples/demo/public/build
```

A contract edit is different: commit its copy under `rust/halogen-schema/contract/v1` in the same change. CI rejects differences.

## Review generated files

Commit generated types, reviewed role snapshots and preview scenes with their sources. A stale-output test writes its result and fails for review. The frozen corpus is expected data: add separate cases with checksums and builder-parity declarations rather than rewriting released values.

| Command or test | Output to review |
|---|---|
| `npm run contract:types --workspace @halogenhq/core`, which `npm run check` runs | `packages/core/src/contract.gen.ts`, generated from `contract/v1` |
| `npm run props:types` | The `.schema.d.ts` beside each of The Forge’s and Shop’s components |
| The demo’s `assert_schema_snapshot` tests | `rust/examples/demo/tests/snapshots` |
| `npx playwright test --project=react visual --update-snapshots` in `conformance/browser` | The screenshot baselines |

## Exercise the feature in The Forge

Place behavior where the magazine’s domain needs it and update its coverage map. Shared backend behavior becomes an HTTP case acting as a seeded `Role`; Rust-specific behavior becomes a domain feature test. Pure logic gets local unit tests. Async behavior needs a test-kit assertion on its framework fake.

Serve only checkout-owned processes on free ports from 8001 upward. Never use the maintainer’s database or server. Keep expected conformance values grounded in the contract.

## Write the docs

Read the writing skill, outline and Shop inventory. Rewrite affected pages whole, attach them to Shop’s section modules and compile application samples against its models. Use language-neutral headings and share protocol and frontend facts in `docs/shared`.

| Sample | Rust fence |
|---|---|
| Application code | `rust,standalone_crate` |
| Test importing from `app::` | `rust,no_run,test_harness` |
| Code the compiler rejects | `rust,compile_fail,standalone_crate` |
| An API specified by an unfinished phase | `rust,ignore`, with the phase in `roadmap` front matter |

```shell
cargo test -p halogen-shop --doc forms::
cargo test -p halogen-shop --doc forms::TextInput
cargo test -p halogen --test docs
```

A previewed sample’s fence number identifies its scene. Keep the number or regenerate and review the scenes. An ignored example names an unfinished phase in front matter.

## Follow the conventions

Use one concept name across languages and the wire. Rust setters distinguish fixed values, operations, expressions, callbacks, abilities and sizes. Flags take no boolean. Format at 120 columns; code samples fit 90. Schema props are camelCase, record attributes keep column names and queries use snake_case. Delete unused code and dependencies with the change that supersedes them.

## Release workflow

Keep one product version across packages and let the release workflow publish dependency-ordered artifacts after CI. Contributors prepare a focused branch and reviewable change; project-wide workflow and release policy live in the [shared contribution guide](../../shared/contributing.md) and [support policy](../../shared/support-policy.md).

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
