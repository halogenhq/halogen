# Contributing

- [The repository](#the-repository)
- [Rust](#rust)
- [The frontend](#the-frontend)
- [The reference app](#the-reference-app)
- [Documentation](#documentation)
- [Conventions](#conventions)

Working on Halogen itself starts here: what lives where in the repository, which checks a change has to pass before it lands, how the guide's samples are compiled, and the conventions the code keeps. Security vulnerabilities are reported privately, never in a public issue or pull request, as [`SECURITY.md`](https://github.com/halogenhq/halogen/blob/main/SECURITY.md) describes.

## The repository

[The repository](https://github.com/halogenhq/halogen) holds the crates and the packages together, and checks out its reference app, The Forge, from [a repository of its own](https://github.com/halogenhq/demo) as a git submodule at `examples/demo`. Clone it with the submodule:

```shell
git clone --recurse-submodules https://github.com/halogenhq/halogen
```

After a plain clone, `git submodule update --init` fetches The Forge, and so does a fresh git worktree, which starts without the submodule's files.

The repository is a Cargo workspace and an npm workspace at the same time:

| Path | Holds |
|---|---|
| `crates/halogen` | The panel and its builders, handlers and middleware, the `Renderer` trait, the commands with Halogen's own generator templates, and this guide. |
| `crates/halogen-schema` | The versioned serde types of the schema and of the props of every page, and the TypeScript that they generate. |
| `crates/halogen-macros` | `#[halogen::resource]` and the rest of the macros. |
| `crates/halogen-react` | The crate of the React [renderer](renderers.md): the `React` type, which implements `halogen::Renderer`, the templates of its generators in `stubs/`, and the bundle that it embeds, committed in `dist/`. |
| `packages/core` | `@halogenhq/core`, the half of the frontend that no UI framework touches: the generated `schema.gen.ts`, the props of custom components and the element contract, the rules that every renderer runs, the colour map, the registry, and the design system's tokens, Tailwind preset, pattern utilities and fonts. |
| `packages/react` | `@halogenhq/react`, the React renderer, whose build writes `crates/halogen-react/dist`. |
| `packages/conformance` | `@halogenhq/conformance`, the suites that every renderer must pass, with the schema corpus in `corpus/` and the fixture custom elements in `elements/`. |
| `examples/demo` | The Forge, the reference app, from its own repository, `halogenhq/demo`, checked out as a submodule. The feature tests, the end-to-end scenarios in its `e2e/` and the benchmark run against it. |
| `docs/roadmap` | The roadmap, each phase's specification, and the decisions behind them. |

The Cargo workspace's members are the crates and `examples/demo`. The root `package.json` declares three groups of npm workspaces: `packages/*`, `examples/demo` and `examples/demo/e2e`. All of them install from the single `package-lock.json` at the root, on the Node version that `.node-version` names. The Forge depends on `halogen` and `halogen-react` by path and on `@halogenhq/react` as a workspace package, so it builds only inside a Halogen checkout, and always against the crates and the renderer of the commit around it.

A UI framework belongs to its renderer and to nothing else. `halogen`, `halogen-schema` and `halogen-macros`, like `@halogenhq/core` and `@halogenhq/conformance`, never import a framework and never name one, whether in code, comments, templates or tests. Whatever needs React goes in `packages/react` or `crates/halogen-react`; whatever doesn't goes in core.

## Rust

Working on the crates takes Rust and a PostgreSQL server. The demo's tests read `DATABASE_URL` and create a database of their own on that server for each test. With it set, run what CI runs:

```shell
export DATABASE_URL=postgres://postgres@127.0.0.1/halogen_demo
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS='-D warnings' cargo doc --no-deps -p halogen -p halogen-schema -p halogen-macros
```

- **Engines.** Besides PostgreSQL, the demo runs on MySQL, MariaDB and SQLite, and a Cargo feature picks each one's driver. CI runs the feature tests on the oldest and the newest supported release of every engine, and The Forge's [README](https://github.com/halogenhq/demo/blob/main/README.md#running-the-tests) gives the command for each.
- **What `halogen` builds without.** The macros generate the database code inside the host crate, so `halogen` needs no database driver, and it needs no renderer either: CI fails when `cargo tree -p halogen -e normal` lists a driver or `halogen-react`. The crate enables laravel-rust's `database` feature, which the host's driver feature completes, so a check, the API docs or the package of `halogen` alone take one driver, as `--features laravel-rust/database-postgres`. CI also lints `halogen` without its default features, `xlsx`, `custom-components` and `generators`. The crate's own tests boot their panels with a fixture renderer, a static bundle in `crates/halogen/tests/support/renderer/`, which proves that the panel takes nothing for granted about React.
- **The renderer contract.** `cargo test -p halogen-react` runs `assert_renderer_conforms::<React>()` against the committed bundle and templates, and fails when the bundle lacks one of the contract's files.
- **Compile-fail tests.** `crates/*/tests/ui` holds them, and `cargo test -p halogen -p halogen-macros --test ui` runs them. Their snapshots keep the compiler's and the framework's wording, so CI compares them only on its `minimum` leg, which pins one toolchain, and they are blessed with `TRYBUILD=overwrite` on that toolchain and the committed `Cargo.lock`.
- **Generated files.** A test that finds its output stale writes it again and fails, so that the next run passes and the diff shows up for review. `cargo test -p halogen-schema` writes `packages/core/src/schema.gen.ts` from the types of the schema and of the props; `cargo test -p halogen --test corpus` writes the schema corpus in `packages/conformance/corpus`, which every renderer renders in its tests (see [The schema](version-support.md#the-schema)); and the demo's `assert_schema_snapshot` tests write `examples/demo/tests/snapshots`, which are committed in The Forge's repository. A frozen version of the corpus never changes: a feature added within it puts its cases in a file of their own.
- **Laravel for Rust.** `halogen` depends on `laravel-rust` through a caret requirement. CI tests the oldest release that it supports, the latest release and the framework's `0.x` branch. Halogen calls only the framework's documented API, and never an item that is `#[doc(hidden)]` or whose name starts with `__`.
- **Performance.** `cargo bench -p halogen-demo --bench panel` measures the requests that the staff make most, at the scales that `BENCH_ROWS` lists, and the `bench` workflow fails a pull request whose numbers regress against main's. The Forge's README explains its variables, and [Positioning](positioning.md#benchmark) publishes the results.

## The frontend

Node is only needed to work on the packages. Every workspace installs at once from the root, on the Node version in `.node-version`, and the root runs their scripts too:

```shell
npm ci
npm run check
npm run types:check
npm test
npm run build
```

- **`npm run check`** starts with the neutrality gate and then runs each workspace's own check, which formats and lints with oxfmt and oxlint. The gate fails when a framework's name appears in the neutral crates and packages, or when a framework is among the dependencies of `@halogenhq/core` or `@halogenhq/conformance`, whose oxlint configurations also refuse to import one. The React renderer's check adds three more. A lint of its strings fails on user-facing text written outside the `en` catalog and on a catalog message that nothing looks up. `ui:check` asks shadcn's CLI, at the version that the package pins, to add every primitive in `components/ui` again as a dry run, and fails unless each file is the registry's own, unedited: the panel's look lives in core's tokens and patterns, and a need that a primitive doesn't meet is met where it is used. `values:check` fails on an arbitrary value, such as `top-[3.5rem]` or a fixed offset like `top-14`, in the renderer's own components, which take their sizes, offsets and layers from the tokens. The E2E package lints with `eslint-plugin-playwright`'s `no-raw-locators` under oxlint, which refuses every raw locator but the `data-halogen-*` hooks, so the scenarios find what they check by role, label and text.
- **`npm test`** runs each workspace's Vitest suites. Core's run in plain Node, with neither a DOM nor a UI framework, and measure the tokens' contrast in light and dark at each density. The React renderer's bind `@halogenhq/conformance` and render the whole schema corpus and the custom elements' cases, and fail on an unknown component, a console error or an axe violation.
- **`npm run build`** builds core and the conformance package in Vite's library mode, and writes the React renderer's bundle to `crates/halogen-react/dist`. While you work, `npm --prefix packages/react run watch` rebuilds the bundle on every change, and The Forge, run with `APP_DEBUG` on, serves the bundle straight from that directory, without a Rust rebuild.

Two outputs of `packages/core` and `packages/react` are committed, and CI fails when either differs from what its sources build:

- `crates/halogen-react/dist`, the renderer's bundle, written by `npm run build` and committed in Halogen;
- the demo's theme, `examples/demo/public/build/halogen/theme.css`, which `npm --prefix examples/demo run build:theme` compiles from the renderer's stylesheet and The Forge's own components, and which is committed in The Forge's repository. CI builds it again inside the checked-out submodule and fails when `git -C examples/demo status` shows a change.

The bundle stays within gzip budgets, which `npm --prefix packages/react run size` checks and CI enforces.

## The reference app

[The Forge](https://github.com/halogenhq/demo) is a software magazine whose newsroom, events and audience use every feature of Halogen, each where the magazine needs it, and never through a model, field or resource that exists only to show the feature off. Its README lists the seeded logins, the layout of the app and the coverage map. A change that adds, moves or removes a feature updates the map in the same commit.

The Forge's code, its coverage map, its feature tests and its end-to-end scenarios live in its own repository, and Halogen's repository records which of its commits the checkout uses. A change to the demo is committed inside `examples/demo`, on a branch of The Forge's repository, and the Halogen commit that goes with it records the submodule's new commit with `git add examples/demo`. A feature that needs both lands as two pull requests: The Forge's, on `halogenhq/demo`, merges first, and then Halogen's, whose submodule pointer names The Forge's merged commit.

To try a change in the browser, run `migrate:fresh --seed` and serve The Forge on a port of its own. `test@example.com` logs in as the admin, and the seed gives every other role a member of staff.

A feature's HTTP tests belong in the demo, among the tests of the domain area that the feature serves, and unit tests of pure logic belong in the crates and the packages.

The end-to-end scenarios run on that seed, in any order, as one Playwright project per renderer. React's project is `react`, and its screenshot baselines live in `e2e/__screenshots__/react/`, taken at 390 and 768 px with touch and at 1024, 1280, 1440 and 1920 px with a mouse, in light and dark mode. A scenario that tests the React renderer's internals carries the `@react` tag, so it runs in that project alone. The screenshots stay the same from one day to the next even though the seed dates its records from the day of the run: they mask every `<time>`, which `e2e/visual.css` holds at one width, along with the audience's monthly growth and this month's writer fees. The dates along a chart's axis are hidden rather than masked, since a mask's box would follow their width and so the day of the run: `visual.css` sets `visibility: hidden` on the renderer contract's `data-halogen-chart-labels` hook, which every renderer puts on the labels of a chart's category axis. The Forge's [README](https://github.com/halogenhq/demo/blob/main/README.md#running-the-e2e-scenarios) explains how to run the scenarios and take the baselines again.

## Documentation

This guide is the Markdown in `crates/halogen/docs`, which ships inside the crate, so each page describes the release that it ships with. A page states what Halogen is and does. A change rewrites every page it touches as a whole, and the history stays in git and in the [changelog](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md).

Every code sample compiles. `halogen` names no database driver and has no models of its own for its doctests, which is why The Forge compiles them: its `src/docs.rs` includes every page of the guide, the repository's and the crate's READMEs and the bundled agent skill as doctests of its library, `app`, and `cargo test -p halogen-demo --doc` runs them against the magazine's models. Each Rust sample is a crate of its own, and its fence says which kind:

- `rust,standalone_crate` marks a sample of the reader's own code. It reads as if it sat in the reader's crate, with paths such as `use crate::models::Post`, which a hidden `# use app::*;` on its first line resolves. A sample that only declares items ends with a hidden `# fn main() {}`, so that rustdoc keeps the items at the crate's root instead of wrapping them in a `main` of its own, where those paths would not resolve.
- `rust,no_run,test_harness` marks a sample that is a test. It imports The Forge as a test under `tests/` does, `use app::admin::resources::PostResource;`, and is compiled without being run.

Neither kind is merged with the others. Under the 2024 edition, rustdoc first compiles every doctest that it can merge as one crate, and compiles them one by one only when that fails. The samples' `crate::` paths can't resolve inside the merged crate, so that compilation is bound to fail, and with the resource macros to expand, rustc took more than an hour to reach the failure before the fallback began.

`cargo test -p halogen --test docs` checks the guide itself, and reads The Forge from the submodule:

- `src/docs.rs` lists every page, so every page is compiled;
- no Rust sample is ignored, and every Rust sample is marked as its own crate in one of the two ways above;
- every link between the pages, and from the crate's README, the repository's README and The Forge's README, reaches a file and a heading that exist, and a link that leaves the crate is absolute, so that it works from the published crate too;
- every row of The Forge's coverage map links the page that documents its feature, apart from the planned phases and the indexes.

## Conventions

- **Names** are Filament 6's for the concepts that the two share, spelled the Rust way: constructors are `new`, arguments are typed (`TextInput::new(Post::title)`, `hidden_on(Operation::Edit)`), actions are types (`call_action::<Publish>()`), and no name starts with `get_`. A predicate starts with `is_`, `has_`, `can_` or `should_`, and an opt-out with `without_`.
- **JSON** is camelCase, with Filament's property names, and query strings are snake_case.
- **Rust** is lean and formatted at `max_width = 120`, with a comment only where the reason for the code isn't obvious. A change deletes whatever it supersedes, and before 1.0 there are no compatibility aliases.
- **Frontend code** sits where its needs put it: types and logic that need no framework in `@halogenhq/core`, components and hooks in the renderer. Each of Halogen's own pages is a variant of `PageComponent`, and `halogen-schema` holds its props type. What a page holds lays out by the width of its own container, through Tailwind's container queries; only what the screen itself changes, such as the sidebar opening over the page or a dialog rising as a sheet on a phone, switches with the window, and it reads the theme's breakpoints rather than a copy of them.
- **Commits** hold one logical change each, under an imperative subject.

[`AGENTS.md`](https://github.com/halogenhq/halogen/blob/main/AGENTS.md) and [`docs/roadmap/decisions.md`](https://github.com/halogenhq/halogen/blob/main/docs/roadmap/decisions.md) record these conventions and the decisions behind them.
