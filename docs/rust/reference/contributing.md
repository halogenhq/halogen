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
| `conformance/corpus`, `conformance/parity` | Frozen schemas and declarations each backend must reproduce |
| `conformance/contract`, `conformance/vectors` | Absent and null values, expressions, field states and naming cases |
| `conformance/http` | The Forge's HTTP cases and Shop's `smoke/` cases |
| `conformance/browser` | Playwright scenarios, accessibility and screenshots |
| `rust/halogen` | Builders, HTTP handlers, middleware, commands, test kit and `Renderer` trait |
| `rust/halogen-schema` | Rust types for schemas and page props |
| `rust/halogen-macros` | Resource and component macros |
| `rust/halogen-react` | Renderer type, generator stubs and embedded bundle |
| `rust/examples/demo` | The Forge, its feature tests, HTTP runner and benchmarks |
| `rust/examples/shop` | Tutorial app, sample files, documentation checks and smoke runner |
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

The contract suite validates and round-trips the corpus and presence cases. Parity compares builder output with frozen examples. The Forge answers the HTTP cases and Shop runs the smoke cases.

Review compiler diagnostics on CI's pinned toolchain with the committed lock file. CI exercises the minimum compiler and Laravel for Rust's minimum release, latest compatible release and development branch.

## Run the frontend checks

Return to the repository root and use the pinned Node toolchain. Build before running checks that inspect the bundle.

```shell
npm ci
npm run build
npm run check
npm run types:check
npm test
```

The checks cover framework independence, unused code, generated types, formatting, catalog strings and browser selectors. Vitest exercises core logic and renderer conformance.

## Leave the build output to CI

Test with local copies of the bundle, catalog and The Forge's assets when their sources change. CI builds and commits those copies after merge.

| Command at the repository root | Local result |
|---|---|
| `npm run build` | Workspace libraries and the bundle in `packages/react/dist/panel` |
| `rm -rf rust/halogen-react/dist && cp -R packages/react/dist/panel rust/halogen-react/dist` | Bundle embedded by the renderer crate |
| `cp packages/core/lang/en.json rust/halogen/resources/lang/en.json` | Catalog embedded by the server crate |
| `npm --prefix rust/examples/demo run build:theme` | The Forge's stylesheet in `public/build/halogen/theme.css` |
| `npm --prefix rust/examples/demo run build:halogen` | The Forge's asset module in `public/build` |

Check the paths for unrelated edits before discarding local build output.

```shell
git restore --source=HEAD --staged --worktree -- rust/halogen-react/dist rust/halogen/resources/lang/en.json rust/examples/demo/public/build
git clean -fdq -- rust/halogen-react/dist rust/examples/demo/public/build
```

For a contract change, include matching copies in `rust/halogen-schema/contract/v1` and `go/schema/contract/v1` in the same change. CI compares both with `contract/v1`.

## Review generated files

Keep generated types, reviewed role snapshots and preview scenes with their sources. If a test writes a changed file and fails, inspect the diff before rerunning it.

| Generator or test | Review |
|---|---|
| `npm run contract:types --workspace @halogenhq/core` | `packages/core/src/contract.gen.ts` |
| `npm run props:types` | The Forge's and Shop's component `.schema.d.ts` files |
| `assert_schema_snapshot` | Role-specific JSON in the application's `tests/snapshots` |
| `npx playwright test --project=react visual --update-snapshots` in `conformance/browser` | Screenshot baselines for an intended visual change |

Preserve released corpus files and checksums. Add a separate case, its checksum and its parity declaration. Derive expected values from the contract and the documented rules.

## Exercise the feature in The Forge

Choose a place where the magazine needs the feature. Describe that use in the demo's coverage map. For behavior shared by both editions, write an HTTP case using a seeded `Role`. Put Rust-specific feature tests beside the domain behavior and unit tests beside pure logic. Supply a test-kit assertion for each asynchronous effect using the framework fake.

Use a database dedicated to your checkout. Start browser servers on a free port from 8001 upward and stop only processes you started.

## Write the docs

Read `.agents/skills/writing-halogen-docs/SKILL.md`, its `outline.md` and `shop.md`. Rewrite each affected page as a whole. Keep the section anchors aligned across editions. Put common protocol and browser details in `docs/shared`.

Write a Rust sample in the Shop file that owns it. Paths in this table start at `rust/examples/shop/`.

| Kind of sample | Where it lives |
|---|---|
| Shop's application code or a shared definition | Its actual file in `src/admin/`, `src/models/`, `database/migrations/`, `tests/` or the module that defines it |
| A variant of the reader's application | A module in `src/docs/<section>/<page>.rs` |
| A test or a variant with discovered items such as listeners, commands, jobs and seeders | `#[laravel::test]` functions and modules in `tests/docs/<section>/<page>.rs`, wired into `tests/docs/main.rs` |
| Code Rust rejects | A trybuild case in `tests/compile_fail/<section>/<page>/<name>.rs` beside its `.stderr` |
| An API awaiting implementation | Frozen in `samples/roadmap/<section>/<page>.rs` with the phase in the page's `roadmap` |
| The historic 0.2 upgrade guide | Frozen in `samples/upgrade/0-2.rs` |

Put `//#region <id>` and `//#endregion <id>` on separate lines around exactly what the reader writes. Use the edition-relative page path without `.md` for `<page>`. Keep existing numbered IDs in `::include[<file>#<page>/<n>]`. Give each additional sample a descriptive `<page>/<kebab-name>` ID, such as `forms/text-input/customer-email`.

Put the include on its own line between blank lines. Resolve the file relative to the page. The site dedents the region. Use `meta` for the reader's file title and any preview description. For a trybuild case, add `lang="rust,compile_fail"` and quote the diagnostic in a following `text` block. Keep Rust and Go code in the Shops.

Run the Cargo commands in `rust/` and lychee at the repository root.

```shell
cargo test -p halogen-shop --test docs_pages
cargo test -p halogen-shop --test docs
cargo test -p halogen-shop --test docs_previews
TRYBUILD=overwrite cargo test -p halogen-shop --test compile_fail
lychee --config lychee.toml --offline 'docs/**/*.md' README.md
```

- `docs_pages` checks pages, sidebars, the outline, front matter, both Shops' includes and regions, frozen samples, preview scenes, links, anchors and rejected words.
- `docs` runs the test samples against seeded Shop.
- `docs_previews` calls the samples' builders and writes `previews/<region>.json`. A stale scene fails the check.
- `compile_fail` runs the rejected programs and compares their diagnostics with the adjacent `.stderr` files. The override above rewrites expectations. Review them and rerun without the override.
- Lychee checks links in CI's `docs` job. Its daily run also checks web links.

## Follow the conventions

Use one name for each concept across editions and the wire. Rust setters take a fixed value or use `_on` for an operation, `_when` for an expression, `_with` for a callback, `_for` for an ability and `_from` for a size. Flags take no argument.

Format Rust at 120 columns. Shop uses 90 columns in `rust/examples/shop/rustfmt.toml` so its samples fit the page. Use camel case for schema props and snake case for query parameters. Keep record attributes in the spelling of their columns. Remove superseded code, tests and dependencies together.

## Release workflow

Keep one product version across packages. Submit a focused change with the checks it needs. After CI, the release workflow publishes packages in dependency order. See the [contribution guide](../../shared/contributing.md) and [support policy](../../shared/support-policy.md) for release responsibilities.

## See also

- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Testing** [Smoke-test every resource](../testing/smoke-tests.md)
- **Reference** [Testing helpers and assertions](../testing/reference.md)
