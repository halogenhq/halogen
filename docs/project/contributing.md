---
title: Contributing
description: Work on Halogen itself, from the repository's layout and the checks a change passes to the conventions of its code and the rules of its docs.
type: how-to
related:
  - project/security-policy
  - project/versions
  - extending/renderer-contract
  - getting-started/example-apps
---

Make a change to Halogen and get it ready to land: set up the repository, run the checks CI runs, and follow the conventions of the code and the docs.

Before you start: a security vulnerability is never reported in a public issue or pull request; follow [Reporting a vulnerability](security-policy.md).

## Find your way around the repository

[The repository](https://github.com/halogenhq/halogen) is a Cargo workspace and an npm workspace at once, holding the crates, the packages, the example apps and the docs:

| Path | Holds |
|---|---|
| `crates/halogen` | The panel and its builders, handlers and middleware, the `Renderer` trait, and the commands with their generator templates |
| `crates/halogen-schema` | The versioned serde types of the schema and of every page's props, and the TypeScript they generate |
| `crates/halogen-macros` | `#[halogen::resource]` and the other macros |
| `crates/halogen-react` | The React renderer's crate: the `React` type, which implements `halogen::Renderer`, its generator templates in `stubs/`, and its bundle, committed in `dist/` |
| `packages/core` | `@halogenhq/core`, the framework-free half of the frontend: the generated `schema.gen.ts`, the logic every renderer runs, the registry, the custom elements' contract, the colour map, and the design tokens and patterns' CSS |
| `packages/react` | `@halogenhq/react`, the React renderer, whose build writes `crates/halogen-react/dist` |
| `packages/conformance` | `@halogenhq/conformance`, the suites every renderer passes, with the schema corpus in `corpus/` and the fixture custom elements in `elements/` |
| `examples/demo` | The Forge, the reference app, where the feature tests, the browser scenarios and the benchmark run |
| `examples/shop` | Shop, the app the docs are written over, which compiles their samples |
| `docs` | These docs |
| `roadmap` | The roadmap, each phase's specification, and the decisions behind them |

The Cargo workspace's members are the crates and the two example apps. The root `package.json` declares the npm workspaces `packages/*`, `examples/demo` and `examples/demo/e2e`, which install from the single `package-lock.json` at the root, on the Node version `.node-version` names. The Forge and Shop depend on `halogen` and `halogen-react` by path, so they always build against the crates of the same commit.

A UI framework belongs to its renderer and nothing else. `halogen`, `halogen-schema` and `halogen-macros`, like `@halogenhq/core` and `@halogenhq/conformance`, never import a framework and never name one, in code, comments, templates or tests. What needs React goes in `packages/react` or `crates/halogen-react`; what doesn't goes in core.

## Run the Rust checks

The crates need Rust and a PostgreSQL server. The demo's tests read `DATABASE_URL` and create a database of their own on that server for each test. With it set, run what CI runs:

```shell
export DATABASE_URL=postgres://postgres@127.0.0.1/halogen_demo
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS='-D warnings' cargo doc --no-deps -p halogen -p halogen-schema -p halogen-macros
```

- **Engines.** The demo also runs on MySQL, MariaDB and SQLite, and a Cargo feature picks each one's driver. CI runs the feature tests on the oldest and newest supported release of each engine, and The Forge's [README](https://github.com/halogenhq/halogen/blob/main/examples/demo/README.md#running-the-tests) gives the command for each.
- **What `halogen` builds without.** The macros generate the database code inside the application's crate, so `halogen` needs no database driver, and it needs no renderer either: CI fails when `cargo tree -p halogen -e normal` lists a driver or `halogen-react`. The crate enables laravel-rust's `database` feature, which the application's driver feature completes, so checking `halogen` alone takes one driver, as `--features laravel-rust/database-postgres`. The crate's own tests boot their panels with a fixture renderer, a static bundle in `crates/halogen/tests/support/renderer/`, which proves the panel assumes nothing about React.
- **The renderer contract.** `cargo test -p halogen-react` runs `assert_renderer_conforms::<React>()` against the committed bundle and templates, and fails when the bundle lacks one of the contract's files.
- **Compile-fail tests.** `crates/*/tests/ui` holds them, and `cargo test -p halogen -p halogen-macros --test ui` runs them. Their snapshots keep the compiler's wording, so CI compares them on one leg that pins one toolchain, and you bless them with `TRYBUILD=overwrite` on that toolchain and the committed `Cargo.lock`.
- **Generated files.** A test that finds its output stale writes it again and fails, so the next run passes and the diff shows up for review. `cargo test -p halogen-schema` writes `packages/core/src/schema.gen.ts`, `cargo test -p halogen --test corpus` writes the schema corpus in `packages/conformance/corpus`, and the demo's `assert_schema_snapshot` tests write `examples/demo/tests/snapshots`. A frozen version of the corpus never changes: a feature added within it puts its cases in a file of their own ([Version support](versions.md#the-schema)).
- **Laravel for Rust.** `halogen` depends on `laravel-rust` through a caret requirement, and CI tests the oldest supported release, the latest release and the framework's `0.x` branch. Halogen calls only the framework's documented API, never an item that is `#[doc(hidden)]` or whose name starts with `__`.
- **Performance.** `cargo bench -p halogen-demo --bench panel` measures the requests the staff make most, at the scales `BENCH_ROWS` lists, and the `bench` workflow fails a pull request whose numbers regress against `main`'s. [Performance](../core-concepts/performance.md) publishes the results.

## Run the frontend checks

Node is needed only to work on the packages. Every workspace installs at once from the root, and the root runs their scripts:

```shell
npm ci
npm run check
npm run types:check
npm test
npm run build
```

- **`npm run check`** starts with the neutrality gate, then runs each workspace's own check, which formats and lints with oxfmt and oxlint. The gate fails when a framework's name appears in the neutral crates and packages, or when a framework is among the dependencies of `@halogenhq/core` or `@halogenhq/conformance`. The React renderer's check adds three more: a lint of its strings, which fails on user-facing text outside the `en` catalog and on a message nothing looks up; `ui:check`, which asks shadcn's CLI, at the pinned version, to add every primitive in `components/ui` again as a dry run and fails unless each file is the registry's own, unedited; and `values:check`, which fails on an arbitrary value such as `top-[3.5rem]` in the renderer's own components. The E2E package lints with `eslint-plugin-playwright`'s `no-raw-locators`, so the scenarios find what they check by role, label and text.
- **`npm test`** runs each workspace's Vitest suites. Core's run in plain Node, with neither a DOM nor a UI framework, and measure the tokens' contrast in light and dark at each density. The React renderer's render the whole schema corpus and the custom elements' cases from `@halogenhq/conformance`, and fail on an unknown component, a console error or an axe violation.
- **`npm run build`** builds core and the conformance package in Vite's library mode, and writes the React renderer's bundle to `crates/halogen-react/dist`. While you work, `npm --prefix packages/react run watch` rebuilds the bundle on every change, and The Forge, run with `APP_DEBUG` on, serves it straight from that folder, without a Rust rebuild.

Two outputs of `packages/core` and `packages/react` are committed, and CI fails when either differs from what its sources build:

- `crates/halogen-react/dist`, the renderer's bundle, which `npm run build` writes;
- the demo's theme, `examples/demo/public/build/halogen/theme.css`, which `npm --prefix examples/demo run build:theme` compiles.

The bundle stays within gzip budgets, which `npm --prefix packages/react run size` checks and CI enforces.

## Land a feature in The Forge

[The Forge](https://github.com/halogenhq/halogen/blob/main/examples/demo/README.md) is a software magazine whose newsroom, events and audience use every feature of Halogen, each where the magazine needs it, never through a model, field or resource that exists only to show the feature. Its README lists the seeded logins, the app's layout and the coverage map, and a change that adds, moves or removes a feature updates the map in the same commit. When the magazine needs something Halogen can't do, record it in the phase that owns the area, rather than working around it in the demo.

A change to Halogen and the change to The Forge that uses it land together in one pull request. A feature's HTTP tests belong in the demo, among the tests of the domain area it serves; unit tests of pure logic belong in the crates and the packages.

To try a change in the browser, run `migrate:fresh --seed` and serve The Forge on a port of its own. The end-to-end scenarios run on that seed, in any order, as one Playwright project per renderer. React's project is `react`, and its screenshot baselines in `e2e/__screenshots__/react/` are taken at 390 and 768 px with touch and at 1024, 1280, 1440 and 1920 px with a mouse, in light and dark mode. They mask every `<time>` and hide the dates along a chart's axis, so they stay the same from day to day. The Forge's [README](https://github.com/halogenhq/halogen/blob/main/examples/demo/README.md#running-the-e2e-scenarios) explains how to run the scenarios and take the baselines again. See [Test in a browser](../testing/browser-tests.md).

## Write the docs

These docs are the Markdown in `docs/`, versioned with the code. The site renders them, and agents read the same files through `llms.txt` and each page's Markdown. The `writing-halogen-docs` skill in `.agents/skills/` holds the outline of every page, the page templates, the code conventions and the style guide; read it before you write a page.

- **A page describes Halogen as it is,** in the present tense. A change to a page rewrites it whole, top to bottom, with no appended notes and no "now", "new" or "previously". History lives in git, the [changelog](changelog.md) and the [upgrade guides](upgrade/index.md).
- **Samples use Shop**, the store of `examples/shop`: `Product`, `Category`, `Order`, `OrderItem`, `Customer` and `User`. A page whose samples need more extends Shop with a model, a column or an enum that a small online store has.
- **Every Rust sample compiles.** `halogen` names no database driver and has no models of its own, so Shop compiles the samples: `examples/shop/src/docs/<section>.rs` attaches each page as a doctest of Shop's library, `app`. Each sample is a crate of its own, and its fence says which kind:

| Sample | Fence |
|---|---|
| Your own code, with a hidden `# use app::*;` so `crate::models::Product` resolves, and a hidden `# fn main() {}` when it only declares items | `rust,standalone_crate` |
| A test, which imports from `app::` as a file under `tests/` does | `rust,no_run,test_harness` |
| Code the compiler rejects | `rust,compile_fail,standalone_crate` |
| An API whose phase isn't done, on a page whose front matter lists the phase, as `roadmap: [P55]` | `rust,ignore` |

A sample's file goes in braces after the attributes, as `rust,standalone_crate {title="src/admin/resources/products.rs"}`. Run one section's samples, or one page's, while you write:

```shell
cargo test -p halogen-shop --doc forms::
cargo test -p halogen-shop --doc forms::TextInput
```

Then check the docs themselves:

```shell
cargo test -p halogen --test docs
```

It checks that every page is in its folder's `meta.json` and the other way round, that every page has its front matter, that every relative link and anchor resolves, that every Rust fence is one of the kinds above, that only a page with a phase that isn't done in `roadmap/README.md` holds ignored samples, that the prose holds none of the skill's rejected words, and that every page is attached in Shop.

## Follow the conventions

- **Names** are Filament 6's for the concepts the two share, spelled the Rust way: constructors are `new`, arguments are typed (`TextInput::new(Product::name)`, `hidden_on(Operation::Edit)`), actions are types (`call_action::<MarkAsShipped>()`), and no name starts with `get_`. A predicate starts with `is_`, `has_`, `can_` or `should_`, and an opt-out with `without_`.
- **JSON** is camelCase, with Filament's property names, and query strings are snake_case.
- **Rust** is lean and formatted at `max_width = 120`, with a comment only where the reason for the code isn't obvious. A change deletes whatever it supersedes, and before 1.0 there are no compatibility aliases.
- **Frontend code** sits where its needs put it: types and logic that need no framework in `@halogenhq/core`, components and hooks in the renderer. Each of Halogen's own pages is a variant of `PageComponent`, and `halogen-schema` holds its props type. What a page holds lays out by the width of its own container; only what the screen itself changes, such as the sidebar opening over the page, switches with the window.
- **Commits** hold one logical change each, under an imperative subject.

[`AGENTS.md`](https://github.com/halogenhq/halogen/blob/main/AGENTS.md) and [`roadmap/decisions.md`](https://github.com/halogenhq/halogen/blob/main/roadmap/decisions.md) record these conventions and the decisions behind them.

## See also

- Reference: [Reporting a vulnerability](security-policy.md)
- Reference: [The renderer contract](../extending/renderer-contract.md)
- Concept: [Shop and The Forge](../getting-started/example-apps.md)
- Reference: [Changelog](changelog.md)
