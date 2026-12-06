# Contributing

- [The repository](#the-repository)
- [Rust](#rust)
- [The frontend](#the-frontend)
- [The reference app](#the-reference-app)
- [Documentation](#documentation)
- [Conventions](#conventions)

Report a security vulnerability privately, as [`SECURITY.md`](https://github.com/halogenhq/halogen/blob/main/SECURITY.md) says, never in a public issue or pull request.

## The repository

Halogen lives in [one repository](https://github.com/halogenhq/halogen): a Cargo workspace of its crates and an npm workspace of its packages.

| Path | Holds |
|---|---|
| `crates/halogen-schema` | The versioned serde types of the schema and of every page's props, and their TypeScript generation. |
| `crates/halogen-macros` | `#[halogen::resource]` and the other macros. |
| `crates/halogen` | The panel, the builders, the handlers and middleware, the `Renderer` trait, the commands and Halogen's own generator templates, and these docs. |
| `crates/halogen-react` | The React [renderer](renderers.md)'s crate: `React`, which implements `halogen::Renderer`, its generator templates in `stubs/`, and the bundle that it embeds in `dist/`, which is committed. |
| `packages/core` | `@halogenhq/core`, the framework-free half of the frontend: the generated `schema.gen.ts`, the props of custom components and the element contract, the rules that a renderer runs, the registry, and Precision's tokens, preset and fonts. |
| `packages/react` | `@halogenhq/react`, the React renderer, which builds into `crates/halogen-react/dist`. |
| `packages/conformance` | `@halogenhq/conformance`, the suites that a renderer passes, with the schema corpus in `corpus/` and the fixture custom elements in `elements/`. |
| `examples/demo` | The Forge, the reference app, which the feature and end-to-end tests run against, with its Playwright scenarios in `e2e/`. |
| `docs/roadmap` | The roadmap, the specification of each phase, and the decisions behind them. |

The root `package.json` declares the npm workspaces, `packages/*`, `examples/demo` and `examples/demo/e2e`, with one lock file, `package-lock.json`, and one Node version, `.node-version`. The demo depends on `@halogenhq/react` as a workspace package, so it builds against the renderer in the repository.

No UI framework goes outside a renderer. `halogen`, `halogen-schema`, `halogen-macros`, `@halogenhq/core` and `@halogenhq/conformance` name none, in code, comments, templates or tests, and import nothing of one; framework code goes in `packages/react` and `crates/halogen-react`, and anything else in core.

## Rust

Rust work needs Rust and PostgreSQL. The demo's tests read `DATABASE_URL`, and each test creates its own database from it:

```shell
export DATABASE_URL=postgres://postgres@127.0.0.1/halogen_demo
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS='-D warnings' cargo doc --no-deps -p halogen -p halogen-schema -p halogen-macros
```

- **Other engines.** The demo also runs on MySQL, MariaDB and SQLite, with a Cargo feature for each driver. Its [README](https://github.com/halogenhq/halogen/blob/main/examples/demo/README.md) has the command for each engine, and CI runs them all.
- **No database driver, no renderer.** The `halogen` crate builds without a database driver, since the database code lives in what its macros generate in the host crate, and without `halogen-react`: CI fails when `cargo tree -p halogen -e normal` has either. `halogen`'s tests boot a panel with a fixture renderer, a static bundle under `crates/halogen/tests/support/renderer/`, which proves that the panel assumes nothing of React.
- **The renderer's contract.** `cargo test -p halogen-react` runs `assert_renderer_conforms::<React>()` on the committed bundle and templates, so a bundle that lacks a file of the contract fails it.
- **Compile-fail tests** live in `crates/*/tests/ui` and run with `cargo test -p halogen -p halogen-macros --test ui`.
- **Generated files.** When you change the schema or the props' types, `cargo test -p halogen-schema` regenerates `packages/core/src/schema.gen.ts`, and `cargo test -p halogen --test corpus` regenerates the schema corpus in `packages/conformance/corpus`, which every renderer is tested against (see [The schema](version-support.md#the-schema)).
- **Laravel for Rust.** Halogen depends on `laravel-rust` with a caret requirement, and CI tests the oldest supported release, the latest one and the framework's `0.x` branch. Use only its documented API, never a `#[doc(hidden)]` or `__`-prefixed item.

## The frontend

Node is needed only to change the packages. Install every workspace from the root, with the Node version of `.node-version`, and run the workspaces' scripts from there:

```shell
npm ci
npm run check
npm run types:check
npm test
npm run build
```

- **`npm run check`** runs the neutrality gate, then each workspace's own check, which formats and lints its code with oxfmt and oxlint. The gate fails on a framework's name in the neutral crates and packages, and on a framework among the dependencies of `@halogenhq/core` and `@halogenhq/conformance`, whose oxlint configurations refuse a framework's import too. The E2E package's lint, `eslint-plugin-playwright`'s `no-raw-locators` under oxlint, refuses a raw locator other than a `data-halogen-*` hook, so the scenarios find what they check by role, label and text.
- **`npm test`** runs each workspace's Vitest: core's with no UI framework installed, and the React renderer's, which binds `@halogenhq/conformance` and renders the schema corpus and the custom elements' cases with no unknown component, console error or axe violation.
- **`npm run build`** builds core and the conformance package in Vite's library mode, and the React renderer's bundle into `crates/halogen-react/dist`. While you work, `npm --prefix packages/react run watch` rebuilds the bundle on each change, and a demo running with `APP_DEBUG` on serves it from that directory without a Rust rebuild.

A change to `packages/react` or `packages/core` rebuilds two committed outputs, which CI fails on when they drift from the sources:

- the renderer's bundle, `crates/halogen-react/dist`, from `npm run build`;
- the demo's theme, `examples/demo/public/build/halogen/theme.css`, from `npm --prefix examples/demo run build:theme`, which compiles the renderer's stylesheet with The Forge's components.

`npm --prefix packages/react run size` checks the bundle's gzip budgets, which CI enforces too.

## The reference app

[The Forge](https://github.com/halogenhq/halogen/blob/main/examples/demo/README.md) is a software magazine whose newsroom, events and audience use every feature where the domain needs it, never in a model, field or resource that exists only to show it. Its README has the seeded logins, the layout and the coverage map; a change that adds, moves or removes a feature updates the map in the same commit.

To try a change in the browser, serve The Forge after `migrate:fresh --seed` on a port of its own, and log in as `test@example.com`, the admin, or as the staff member of another role. Its end-to-end scenarios run on that seed in any order, as one Playwright project per renderer, `react`, with its screenshot baselines under `e2e/__screenshots__/react/`. A scenario about the React renderer's internals carries the `@react` tag and runs only in that project. The README says how to run them.

Write a feature's HTTP tests in the demo, among the tests of the domain area where the feature lives, and unit tests for pure logic in the crates and the packages.

## Documentation

These pages are Markdown in `crates/halogen/docs`, which ships inside the crate, so a page describes the version it ships with. Each page describes Halogen as it is: a change rewrites the pages it touches as a whole, and history lives in git and the [changelog](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md).

Every code sample compiles. The Forge's `src/docs.rs` includes each page, the two READMEs and the agent skill as doctests, which `cargo test -p halogen-demo --doc` runs against its models, so every example comes from its domain:

- A Rust sample that only declares items starts with `# use app::*;` and ends with `# fn main() {}`.
- A test sample is `rust,no_run,test_harness`.

`cargo test -p halogen --test docs` checks that every page is a doctest, that no Rust sample is ignored, that every link between the pages and from the READMEs resolves to a file and a heading, and that each row of The Forge's coverage map links its page.

## Conventions

- **Names** follow Filament 6 for shared concepts, in Rust's form: constructors are `new`, arguments are typed (`TextInput::new(Post::title)`, `hidden_on(Operation::Edit)`), actions are types (`call_action::<Publish>()`), and nothing starts with `get_`. Predicates start with `is_`, `has_`, `can_` or `should_`, and opt-outs with `without_`.
- **JSON** is camelCase, with Filament's property names; query strings are snake_case.
- **Code** is lean Rust at `max_width = 120`, with a comment only for a non-obvious why. A change deletes what it supersedes, with no compatibility aliases before 1.0.
- **Frontend code** goes where it belongs: types and framework-free logic in `@halogenhq/core`, components and hooks in the renderer, and a page of Halogen's own as a variant of `PageComponent` with a props type in `halogen-schema`.
- **Commits** hold one logical change each, with an imperative subject.

[`AGENTS.md`](https://github.com/halogenhq/halogen/blob/main/AGENTS.md) and [`docs/roadmap/decisions.md`](https://github.com/halogenhq/halogen/blob/main/docs/roadmap/decisions.md) record the conventions and the decisions behind them.
