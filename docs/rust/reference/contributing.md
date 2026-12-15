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

Prepare your Rust change with its tests, a use in The Forge and documentation built around Shop. Start with the repository's `AGENTS.md`, the skill for the area and the [shared contribution guide](../../shared/contributing.md).

## Find the code you need

Run Cargo in `rust/` and npm at the repository root. Start at the contract for a change that crosses the server and browser.

| Path | What to look for |
|---|---|
| `contract/v1` | JSON Schema definitions for the data both editions send |
| `conformance/corpus` | The frozen schemas that each backend's builders reproduce and every renderer draws |
| `conformance/parity` | The corpus files a language doesn't build yet, in `known-missing.json`, and the differences it keeps on purpose, in `accepted.json` |
| `conformance/contract`, `conformance/vectors` | Absent and null values, expressions, field states and naming cases |
| `conformance/http` | The HTTP cases that both Forges answer, and Shop's `smoke/` cases |
| `conformance/previews` | The frozen scene of each previewed docs sample, by region, which both editions compare their samples with |
| `conformance/browser` | Playwright scenarios, accessibility and screenshots |
| `rust/halogen` | Builders, HTTP handlers, middleware, commands, test kit and `Renderer` trait |
| `rust/halogen-schema` | Rust types for schemas and page props |
| `rust/halogen-macros` | Resource and component macros |
| `rust/halogen-react` | Renderer type, generator stubs and embedded bundle |
| `rust/examples/demo` | The Forge, its feature tests, HTTP case runner and benchmarks |
| `rust/examples/shop` | Tutorial app, documentation checks, smoke case runner and the docs crates in `docs/` |
| `packages/core` | Shared types, logic, registry, styles, custom elements and English catalog |
| `packages/react` | Renderer pages, layouts, hooks and components |
| `packages/conformance` | Renderer checks for the corpus and element fixtures |
| `docs`, `roadmap` | User guides, phase specifications and design decisions |

## Run the Rust checks

Start at the repository root with a dedicated database and a user who can create test databases. Install Cargo Machete once. The workspace includes applications that supply database drivers. A standalone documentation build needs an explicit driver feature.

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

The contract suite validates and round-trips the corpus and presence cases. Parity builds the cases of every corpus file with the real builders and compares the builders' parts with the frozen file. The Forge answers the HTTP cases and Shop runs the smoke cases, each case as a test of its own, so `cargo test -p halogen-demo --test conformance -- lists/` runs the cases under `lists/`.

`rust/rust-toolchain.toml` pins the toolchain that rustup installs for these commands. Review compiler diagnostics on it with the committed lock file, which holds Laravel for Rust's minimum release. Each pull request also checks the published crates on the minimum compiler, and a nightly run tests Laravel for Rust's latest compatible release and development branch.

## Run the frontend checks

Return to the repository root and use the pinned Node toolchain. Build before running checks that inspect the bundle.

```shell
npm ci
npm run copies
npm run check
npm run types:check
npm test
```

The checks cover framework independence, unused code, generated types, formatting, catalog strings and browser selectors. Vitest exercises core logic and renderer conformance.

## Leave the build output to CI

Test with local copies of the bundle, catalog and The Forge's assets when their sources change. `npm run copies` builds the workspaces and writes them, and CI builds and commits them after merge.

| Source | Local copy |
|---|---|
| `packages/react/dist/panel` | The bundle in `rust/halogen-react/dist` and `go/react/dist` |
| `packages/core/lang/en.json` | The catalog in `rust/halogen/resources/lang/en.json` and `go/lang/en.json` |
| `rust/halogen-react/stubs` | The generators' stubs in `go/react/stubs` |
| The Forge's `resources/lang/halogen` | The Go Forge's catalogs |
| The Forge's theme and components | Its stylesheet and asset module in `rust/examples/demo/public/build` |

Check the paths for unrelated edits, then put the committed copies back before you commit.

```shell
npm run copies:restore
```

For a contract change, include matching copies in `rust/halogen-schema/contract/v1` and `go/schema/contract/v1` in the same change. `npm run copies:check` compares both with `contract/v1`, as CI does.

## Review generated files

Keep generated types and reviewed role snapshots with their sources. If a test writes a changed file and fails, inspect the diff before rerunning it.

| Generator or test | Review |
|---|---|
| `npm run contract:types --workspace @halogenhq/core` | `packages/core/src/contract.gen.ts` |
| `npm run props:types` | The Forge's and Shop's component `.schema.d.ts` files |
| `assert_schema_snapshot` | Role-specific JSON in the application's `tests/snapshots` |
| The `update snapshots` label on the pull request | Screenshot baselines for an intended visual change, which CI retakes and commits to the branch |

The corpus, the HTTP cases and the preview scenes are expected data, which no test writes. Preserve released corpus files and checksums: a new behaviour adds a corpus file of its own, with its checksum and its Rust declaration in `rust/halogen/tests/parity/declarations.rs` under the file's name, and Rust's entry leaves `conformance/parity/known-missing.json` in the same change. A difference that Rust keeps on purpose is an entry of `conformance/parity/accepted.json`, with the replaced values and a note. Derive expected values from the contract and the documented rules.

## Exercise the feature in The Forge

Choose a place where the magazine needs the feature. Describe that use in the demo's coverage map. For behaviour shared by both editions, write an HTTP case acting as a seeded `Role`, with the environment it needs in its `env` and the records it needs in The Forge's seed. Put Rust-specific feature tests beside the domain behaviour and unit tests beside pure logic. Supply a test-kit assertion for each asynchronous effect using the framework fake.

Use a database dedicated to your checkout. Start browser servers on a free port from 8001 upward and stop only processes you started.

## Write the docs

Read `.agents/skills/writing-halogen-docs/SKILL.md`, its `outline.md` and `shop.md`. Rewrite each affected page as a whole. Keep the section anchors aligned across editions. Put common protocol and browser details in `docs/shared`.

Write a Rust sample in the Shop file that owns it. Paths in this table start at `rust/examples/shop/`.

| Kind of sample | Where it lives |
|---|---|
| Shop's application code or a shared definition | Its actual file in `src/admin/`, `src/models/`, `database/migrations/`, `tests/` or the module that defines it |
| A variant of the reader's application | A module of the docs crate of its group, `docs/<group>/src/<page>.rs` |
| A test or a variant with discovered items such as listeners, commands, jobs and seeders | `#[laravel::test]` functions in `docs/<group>/tests/samples/<page>.rs`, which run against seeded Shop |
| Code Rust rejects | A trybuild case in `tests/compile_fail/<section>/<page>/<name>.rs` beside its `.stderr` |
| An API awaiting implementation | Frozen in `samples/roadmap/<section>/<page>.rs` with the phase in the page's `roadmap` |
| The historic 0.2 upgrade guide | Frozen in `samples/upgrade/0-2.rs` |

Put `//#region <id>` and `//#endregion <id>` on separate lines around exactly what the reader writes. Use the edition-relative page path without `.md` for `<page>`. Keep existing numbered IDs in `::include[<file>#<page>/<n>]`. Give each additional sample a descriptive `<page>/<kebab-name>` ID, such as `forms/text-input/customer-email`.

Put the include on its own line between blank lines. Resolve the file relative to the page. The site dedents the region. Use `meta` for the reader's file title and any preview description. For a trybuild case, add `lang="rust,compile_fail"` and quote the diagnostic in a following `text` block. Keep Rust and Go code in the Shops.

A sample with a `preview` has a frozen scene in `conformance/previews/<region>.json`: the parts that both editions compare, such as the form, the table, the infolist, the record actions, a resource page's props, a widget's data or a toast, beside the records and options that only the renderer and the site read. The previews' crate builds each previewed sample's parts, or requests its resource page from seeded Shop as an admin, and compares them with the scene. A sample whose parts differ from its scene fails, and its parts are written under the crate's `CARGO_TARGET_TMPDIR` for review, so you change the scene by hand.

Run the Cargo commands in `rust/` and lychee at the repository root.

```shell
cargo test -p halogen-shop --test docs_pages
cargo test -p halogen-shop-docs-forms
cargo test -p halogen-shop-docs-previews --test forms
TRYBUILD=overwrite cargo test -p halogen-shop --test compile_fail
lychee --config lychee.toml --offline 'docs/**/*.md' README.md
```

- `docs_pages` checks pages, sidebars, the outline, front matter, both Shops' includes and regions, frozen samples, preview scenes, links, anchors and rejected words.
- Each docs crate, such as `halogen-shop-docs-forms`, compiles its group's variants and runs its test samples against seeded Shop.
- `halogen-shop-docs-previews` compares each previewed sample with its frozen scene, one target per section, and each scene is a test of its own.
- `compile_fail` runs the rejected programs and compares their diagnostics with the adjacent `.stderr` files. The override above rewrites expectations. Review them and rerun without the override.
- CI's `docs` job checks links offline, and the nightly run checks web links too.

## Follow the conventions

Use one name for each concept across editions and the wire. Rust setters take a fixed value or use `_on` for an operation, `_when` for an expression, `_with` for a callback, `_for` for an ability and `_from` for a size. Flags take no argument.

Format Rust at 120 columns. Shop uses 90 columns in `rust/examples/shop/rustfmt.toml` so its samples fit the page. Use camel case for schema props and snake case for query parameters. Keep record attributes in the spelling of their columns. Remove superseded code, tests and dependencies together.

## Open the pull request

Submit a focused change with the checks it needs. CI runs the checks of the areas the change touches, and its `ci` check reports them all; the pull request merges once it passes. The `e2e` label runs the browser suite against both Forges, and the `update snapshots` label retakes the screenshot baselines for an intended visual change.

## Release workflow

Keep one product version across packages. The release branch passes CI with the full matrix, then the release workflow publishes packages in dependency order. See the [contribution guide](../../shared/contributing.md) and [support policy](../../shared/support-policy.md) for release responsibilities.

## See also

- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Testing** [Smoke-test every resource](../testing/smoke-tests.md)
- **Reference** [Testing helpers and assertions](../testing/reference.md)
