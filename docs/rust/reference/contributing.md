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

Read `AGENTS.md`, the `writing-laravel-rust-packages` skill and the [shared contribution guide](../../shared/contributing.md). A Rust change includes its tests, a use in The Forge where the magazine needs it and documentation with samples in Shop.

## Find the code you need

Run Cargo in `rust/` and npm at the repository root. Start a change to the wire in `contract/v1`. Shared browser logic belongs in core and framework-specific code in the renderer.

| Path | What to look for |
|---|---|
| `contract/v1` | JSON Schema definitions for the data both editions send |
| `conformance/corpus` | The frozen schemas that each backend's builders reproduce and every renderer draws |
| `conformance/parity` | The corpus files a language doesn't build yet, in `known-missing.json`, and the differences it keeps on purpose, in `accepted.json` |
| `conformance/contract`, `conformance/vectors` | Absent and null values, expressions, field states and naming cases |
| `conformance/http` | The HTTP cases that both Forges answer, and Shop's `smoke/` cases |
| `conformance/dev-mcp` | The development server's tools, the calls that both Forges answer, and the cases of its docs search |
| `conformance/previews` | The frozen scene of each previewed docs sample, by region, which both editions compare their samples with |
| `conformance/browser` | Playwright scenarios, accessibility and screenshots |
| `rust/halogen` | Builders, HTTP handlers, middleware, commands, test kit and `Renderer` trait |
| `rust/halogen-schema` | Rust types for schemas and page props |
| `rust/halogen-macros` | Resource, page and component macros |
| `rust/halogen-react` | The renderer's type, with CI's copies of the bundle in `dist/` and of the generator stubs in `stubs/` |
| `rust/examples/demo` | The Forge, its feature tests, HTTP case runner and benchmarks, and the coverage map of both editions |
| `rust/examples/shop` | Tutorial app, documentation checks, smoke case runner and the docs crates in `docs/` |
| `packages/core` | Shared types, logic, registry, styles, custom elements and interface keys for English and Vietnamese |
| `packages/react` | Renderer pages, layouts, hooks, components and generator stubs |
| `packages/conformance` | Renderer checks for the corpus and element fixtures |
| `docs`, `roadmap` | User guides, phase specifications and design decisions |

## Run the Rust checks

Use a dedicated database and a user who can create test databases. Install Cargo Machete once. The workspace includes applications that supply database drivers, while a documentation build of the crates alone names a driver feature.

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

`rust/rust-toolchain.toml` pins the toolchain that rustup installs for these commands. The compiler's diagnostics in the rejected samples come from it and from the committed lock file, which holds Laravel for Rust's minimum release. A pull request runs on both. A nightly run checks the minimum compiler that the published crates promise, every database engine, and Laravel for Rust's latest compatible release and development branch.

## Run the frontend checks

Run these at the repository root with the Node version that `package.json` asks for. The bundle's checks read a build, so `npm run copies` comes first.

```shell
npm ci
npm run copies
npm run check
npm run types:check
npm test
```

The checks cover framework independence, unused code, generated types, formatting, catalog strings and browser selectors. Vitest exercises core logic and renderer conformance.

## Leave the build output to CI

Core and every official plugin maintain complete [English and Vietnamese catalogs](../panels/languages.md). Change both translations together. Core's `packages/core/lang/en.json` defines the message keys. The Forge loads the Vietnamese interface messages from `resources/lang/halogen/vi.json` alongside its own column names. Edit the source under `rust/examples/demo` and let CI copy it to Go.

The coverage test in `rust/examples/demo/tests/panel/i18n.rs` checks Vietnamese against the English keys. Vietnamese uses `.other` for every count. The panel's boot check covers every locale in each registered plugin catalog, including those the panel doesn't offer.

A backend package can embed files only within its directory. Use `npm run copies` to build local copies when you need them.

| Source | CI copies |
|---|---|
| `packages/react/dist/panel` | `rust/halogen-react/dist` and `go/react/dist` |
| `packages/react/stubs` | `rust/halogen-react/stubs` and `go/react/stubs` |
| `packages/core/lang/en.json` | The fallback in `rust/halogen/resources/lang/en.json` and `go/internal/lang/en.json` |
| `rust/examples/demo/resources/lang` | The Go Forge's interface and application catalogs under `go/examples/demo/resources/lang` |
| `docs` | The `docs.json` files for `halogen:mcp` in `rust/halogen/resources/dev-mcp` and `go/internal/devmcp/resources` |
| The Forge's theme and components | Its stylesheet and asset module in `rust/examples/demo/public/build` |

Edit the source of each copy. Check for unrelated edits before restoring the committed build output.

```shell
npm run copies:restore
```

Include both backend copies of `contract/v1` and `conformance/dev-mcp/server.json` when changing their sources. The contract copies live in `rust/halogen-schema/contract/v1` and `go/schema/contract/v1`. CI runs `npm run copies:check` to compare each copy with its source.

## Review generated files

Generated types and role snapshots go in the same commit as their sources. If a test writes a changed file and fails, inspect the diff before you run it again.

| Generator or test | Review |
|---|---|
| `npm run contract:types --workspace @halogenhq/core` | `packages/core/src/contract.gen.ts` |
| `npm run props:types` | The Forge's and Shop's component `.schema.d.ts` files |
| `assert_schema_snapshot` | Role-specific JSON in the application's `tests/snapshots` |
| The `update snapshots` label on the pull request | Screenshot baselines for an intended visual change, which CI retakes and commits to the branch |

The corpus, the HTTP cases and the preview scenes are expected data, which no test writes. Derive their values from the contract and the documented rules, and leave released corpus files and checksums as they are.

A new behaviour adds a corpus file with its checksum, and a Rust declaration in `rust/halogen/tests/parity/declarations.rs` under the file's name. Rust's entry leaves `conformance/parity/known-missing.json` in the same change. A difference that Rust keeps on purpose is an entry of `conformance/parity/accepted.json`, with the replaced values and a note.

## Exercise the feature in The Forge

Choose a place where the magazine needs the feature, and describe that use in the [coverage map](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/README.md#coverage-map).

| What you check | Where its test goes |
|---|---|
| Behaviour that both editions share | An HTTP case that acts as a seeded `Role`, with its environment in `env` and its records in The Forge's seed |
| Behaviour that only Rust shows | A feature test in The Forge, in the area of its domain |
| Pure logic | Unit tests beside it |
| An asynchronous effect | An assertion of the test kit over the framework's fake |

Use a database dedicated to your checkout. Start browser servers on a free port from 8001 upward, and stop only the processes you started.

## Write the docs

Read `.agents/skills/writing-halogen-docs/SKILL.md`, its `outline.md` and `shop.md`. Rewrite each affected page as a whole, with the same section anchors in both editions. Common protocol and browser details go in `docs/shared`.

A Rust sample is a region of the Shop file that owns it. Paths in this table start at `rust/examples/shop/`.

| Kind of sample | Where it lives |
|---|---|
| Shop's application code or a shared definition | Its actual file in `src/admin/`, `src/models/`, `database/migrations/`, `tests/` or the module that defines it |
| A variant of the reader's application | A module of the docs crate of its group, `docs/<group>/src/<page>.rs` |
| A test or a variant with discovered items such as listeners, commands, jobs and seeders | `#[laravel::test]` functions in `docs/<group>/tests/samples/<page>.rs`, which run against seeded Shop |
| Code Rust rejects | A trybuild case in `tests/compile_fail/<section>/<page>/<name>.rs` beside its `.stderr` |
| An API awaiting implementation | Frozen in `samples/roadmap/<section>/<page>.rs` with the phase in the page's `roadmap` |
| The newest upgrade guide's code | Trybuild cases in `tests/compile_fail/upgrade/` for the code before, and the docs crate `docs/upgrade` for the code after |
| An older upgrade guide's code | Frozen in `samples/upgrade/<guide>.rs`, such as `0-3.rs` |

Put `//#region <id>` and `//#endregion <id>` on separate lines around exactly what the reader writes. An ID is the page's path in its edition without `.md`, then a descriptive name, such as `forms/text-input/customer-email`. Existing numbered IDs, `<page>/<n>`, stay as they are.

A page shows the region with `::include[<file>#<id>]`, on a line of its own between blank lines, with the file's path relative to the page. `meta` gives the reader's file title and any preview description. For a trybuild case, add `lang="rust,compile_fail"` and quote the diagnostic in a `text` block right after it. Pages hold no Rust or Go code of their own.

A sample with a `preview` has a frozen scene in `conformance/previews/<region>.json`. The scene holds the parts that both editions compare, such as the form, the table, the infolist, the record actions, a resource page's props, a widget's data or a toast. Beside them are the records and options that only the renderer and the site read.

The previews' crate builds each previewed sample's parts, or requests its resource page from seeded Shop as an admin, and compares them with the scene. When they differ, the test fails and writes the sample's parts under the crate's `CARGO_TARGET_TMPDIR`. Review them, then change the scene by hand.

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
- `compile_fail` runs the rejected programs and compares their diagnostics with the adjacent `.stderr` files. The override above rewrites those files, so review them and run the test again without it.
- CI's `docs` job checks links offline, and the nightly run checks web links too.

## Follow the conventions

Use one name for each concept across editions and the wire. Rust setters take a fixed value or use `_on` for an operation, `_when` for an expression, `_with` for a callback, `_for` for an ability and `_from` for a size. Flags take no argument.

Format Rust at 120 columns. Shop uses 90 columns in `rust/examples/shop/rustfmt.toml` so its samples fit the page. Use camel case for schema props and snake case for query parameters. Keep record attributes in the spelling of their columns. Remove superseded code, tests and dependencies together.

## Open the pull request

Submit a focused change with the checks it needs. CI runs the checks of the areas the change touches, and its `ci` check reports them all. The pull request merges once that check passes. The `e2e` label runs the browser suite against both Forges, and the `update snapshots` label retakes the screenshot baselines for an intended visual change.

## Release workflow

Keep one product version across packages. The release branch passes CI with the full matrix, then the release workflow publishes packages in dependency order. See the [contribution guide](../../shared/contributing.md) and [support policy](../../shared/support-policy.md) for release responsibilities.

## See also

- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Testing** [Smoke-test every resource](../testing/smoke-tests.md)
- **Reference** [Testing helpers and assertions](../testing/reference.md)
