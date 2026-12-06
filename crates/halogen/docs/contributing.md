# Contributing

- [The repository](#the-repository)
- [Rust](#rust)
- [The frontend](#the-frontend)
- [The reference app](#the-reference-app)
- [Documentation](#documentation)
- [Conventions](#conventions)

This page is for working on Halogen itself: where its code lives, the checks that a change passes before it lands, and the conventions it follows. A security vulnerability is never reported in a public issue or pull request; [`SECURITY.md`](https://github.com/halogenhq/halogen/blob/main/SECURITY.md) explains how to report one privately.

## The repository

Everything is in [one repository](https://github.com/halogenhq/halogen), which is both a Cargo workspace, for the crates, and an npm workspace, for the packages:

| Path | Holds |
|---|---|
| `crates/halogen` | The panel and its builders, handlers and middleware, the `Renderer` trait, the commands with Halogen's own generator templates, and this guide. |
| `crates/halogen-schema` | The versioned serde types of the schema and of the props of every page, and the TypeScript that they generate. |
| `crates/halogen-macros` | `#[halogen::resource]` and the rest of the macros. |
| `crates/halogen-react` | The crate of the React [renderer](renderers.md): the `React` type, which implements `halogen::Renderer`, the templates of its generators in `stubs/`, and the bundle that it embeds, committed in `dist/`. |
| `packages/core` | `@halogenhq/core`, the half of the frontend that no UI framework touches: the generated `schema.gen.ts`, the props of custom components and the element contract, the rules that every renderer runs, the registry, and Precision's tokens, preset and fonts. |
| `packages/react` | `@halogenhq/react`, the React renderer, whose build writes `crates/halogen-react/dist`. |
| `packages/conformance` | `@halogenhq/conformance`, the suites that every renderer must pass, with the schema corpus in `corpus/` and the fixture custom elements in `elements/`. |
| `examples/demo` | The Forge, the reference app that the feature and end-to-end tests run against; its Playwright scenarios are in `e2e/`. |
| `docs/roadmap` | The roadmap, each phase's specification, and the decisions behind them. |

The npm workspaces are `packages/*`, `examples/demo` and `examples/demo/e2e`, which the root `package.json` declares. They share one lock file, `package-lock.json`, and one Node version, the one in `.node-version`. The demo takes `@halogenhq/react` as a workspace package, so it always builds against the renderer in the same checkout.

A UI framework stays inside its renderer. The crates `halogen`, `halogen-schema` and `halogen-macros`, and the packages `@halogenhq/core` and `@halogenhq/conformance`, neither import a framework nor name one, in code, comments, templates or tests. Code that needs React belongs in `packages/react` or `crates/halogen-react`, and everything else in core.

## Rust

The Rust side needs Rust and PostgreSQL. Point `DATABASE_URL` at a server: the demo's tests read it, and each test creates a database of its own there. Then run the same checks that CI runs:

```shell
export DATABASE_URL=postgres://postgres@127.0.0.1/halogen_demo
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS='-D warnings' cargo doc --no-deps -p halogen -p halogen-schema -p halogen-macros
```

- **Every engine.** The demo runs on MySQL, MariaDB and SQLite as well, each through a Cargo feature for its driver. CI runs them all, and the demo's [README](https://github.com/halogenhq/halogen/blob/main/examples/demo/README.md) gives the command for each.
- **A crate without a driver or a renderer.** The database code lives in what the macros generate inside the host crate, so `halogen` builds without a database driver. It builds without `halogen-react` too, and CI fails when `cargo tree -p halogen -e normal` lists either. `halogen`'s own tests boot their panels with a fixture renderer, a static bundle in `crates/halogen/tests/support/renderer/`, which shows that the panel assumes nothing about React.
- **The renderer's contract.** `cargo test -p halogen-react` runs `assert_renderer_conforms::<React>()` against the committed bundle and templates, so a bundle that is missing one of the contract's files fails it.
- **Compile-fail tests.** They are in `crates/*/tests/ui`, and `cargo test -p halogen -p halogen-macros --test ui` runs them.
- **Generated files.** A change to the types of the schema or of the props is followed by two regenerations: `cargo test -p halogen-schema` writes `packages/core/src/schema.gen.ts`, and `cargo test -p halogen --test corpus` writes the schema corpus in `packages/conformance/corpus`, which every renderer renders in its tests (see [The schema](version-support.md#the-schema)).
- **Laravel for Rust.** `halogen` requires `laravel-rust` with a caret requirement, and CI tests the oldest release it supports, the latest release and the framework's `0.x` branch. Halogen uses only the framework's documented API, and never an item that is `#[doc(hidden)]` or starts with `__`.

## The frontend

Node is needed only to work on the packages. Install every workspace at once from the root, with the Node version that `.node-version` names, and run their scripts from there too:

```shell
npm ci
npm run check
npm run types:check
npm test
npm run build
```

- **`npm run check`** first runs the neutrality gate, and then each workspace's own check, which formats and lints its code with oxfmt and oxlint. The gate fails when a framework's name appears in the neutral crates and packages, or when a framework is among the dependencies of `@halogenhq/core` or `@halogenhq/conformance`; the oxlint configurations of those two packages also refuse to import one. The E2E package lints with `eslint-plugin-playwright`'s `no-raw-locators` under oxlint, which refuses every raw locator except the `data-halogen-*` hooks, so the scenarios find what they check by its role, label and text.
- **`npm test`** runs the Vitest suites of the workspaces. Core's run in plain Node, without a DOM or a UI framework. The React renderer's bind `@halogenhq/conformance` and render the whole schema corpus and the custom elements' cases, failing on an unknown component, a console error or an axe violation.
- **`npm run build`** builds core and the conformance package in Vite's library mode, and the React renderer's bundle into `crates/halogen-react/dist`. During development, `npm --prefix packages/react run watch` rebuilds the bundle on every change, and a demo running with `APP_DEBUG` on serves it straight from that directory, with no Rust rebuild.

Two outputs that a change to `packages/react` or `packages/core` affects are committed, and CI fails when either differs from what its sources build:

- the renderer's bundle in `crates/halogen-react/dist`, which `npm run build` writes;
- the demo's theme, `examples/demo/public/build/halogen/theme.css`, which `npm --prefix examples/demo run build:theme` compiles from the renderer's stylesheet and The Forge's components.

The bundle also has gzip budgets, which `npm --prefix packages/react run size` checks and CI enforces.

## The reference app

[The Forge](https://github.com/halogenhq/halogen/blob/main/examples/demo/README.md) is a software magazine. Its newsroom, events and audience use every feature of Halogen at the place where the magazine needs it, and never through a model, field or resource that exists only to show the feature off. Its README lists the seeded logins, the app's layout and the coverage map, and a change that adds, moves or removes a feature updates the map in the same commit.

To see a change in the browser, run `migrate:fresh --seed` and serve The Forge on a port of its own. `test@example.com` logs in as the admin, and the seed has a member of staff for each other role.

The end-to-end scenarios run on that seed, in any order, as one Playwright project per renderer; React's project is `react`, and its screenshot baselines are in `e2e/__screenshots__/react/`. A scenario that tests how the React renderer works inside carries the `@react` tag, so it runs in that project alone. The screenshots hold still from one run to the next: they mask every `<time>`, which `e2e/visual.css` sets to one width, as well as the audience's monthly growth and this month's writer fees, and `visual.css` hides the dates along a chart's x-axis, through Recharts' `.recharts-xAxis-tick-labels` class, because a mask over them would follow their width and so the day of the run. The README explains how to run the scenarios and update the baselines.

A feature's HTTP tests go in the demo, among the tests of the domain area that the feature serves. Unit tests of pure logic go in the crates and the packages.

## Documentation

This guide is the Markdown in `crates/halogen/docs`. It ships inside the crate, so each page describes the version that it ships with. A page describes Halogen as it is: a change rewrites every page it touches as a whole, and the history stays in git and in the [changelog](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md).

Every code sample compiles. The Forge's `src/docs.rs` includes each page, the two READMEs and the agent skill as doctests, and `cargo test -p halogen-demo --doc` runs them against The Forge's models, so every example comes from the magazine's domain. Two conventions keep the samples short:

- a Rust sample that only declares items starts with `# use app::*;` and ends with `# fn main() {}`;
- a sample that is a test is marked `rust,no_run,test_harness`.

`cargo test -p halogen --test docs` checks the guide itself: every page is a doctest, no Rust sample is ignored, every link between the pages and from the READMEs reaches a file and a heading that exist, and every row of The Forge's coverage map links the page that documents its feature.

## Conventions

- **Names** are Filament 6's for the concepts the two share, written as Rust writes them: constructors are `new`, arguments are typed (`TextInput::new(Post::title)`, `hidden_on(Operation::Edit)`), actions are types (`call_action::<Publish>()`), and no name starts with `get_`. A predicate starts with `is_`, `has_`, `can_` or `should_`, and an opt-out with `without_`.
- **JSON** is camelCase and uses Filament's property names. Query strings are snake_case.
- **Rust** is lean, formatted at `max_width = 120`, with a comment only where the reason for the code isn't obvious. A change deletes whatever it supersedes, and there are no compatibility aliases before 1.0.
- **Frontend code** goes where it belongs: types and logic that need no framework in `@halogenhq/core`, components and hooks in the renderer, and each of Halogen's own pages as a variant of `PageComponent`, with its props type in `halogen-schema`.
- **Commits** each hold one logical change, under an imperative subject.

The conventions, and the decisions behind them, are recorded in [`AGENTS.md`](https://github.com/halogenhq/halogen/blob/main/AGENTS.md) and [`docs/roadmap/decisions.md`](https://github.com/halogenhq/halogen/blob/main/docs/roadmap/decisions.md).
