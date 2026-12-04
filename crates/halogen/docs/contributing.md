# Contributing

- [The repository](#the-repository)
- [Rust](#rust)
- [The frontend](#the-frontend)
- [The reference app](#the-reference-app)
- [Documentation](#documentation)
- [Conventions](#conventions)

Report a security vulnerability privately, as [`SECURITY.md`](https://github.com/halogenhq/halogen/blob/main/SECURITY.md) says, never in a public issue or pull request.

## The repository

Halogen lives in [one repository](https://github.com/halogenhq/halogen), a Cargo workspace:

| Path | Holds |
|---|---|
| `crates/halogen-schema` | The versioned serde types of the schema, and their TypeScript generation. |
| `crates/halogen-macros` | `#[halogen::resource]` and the other macros. |
| `crates/halogen` | The panel, the builders, the handlers and middleware, the commands, these docs, and the embedded bundle in `dist/`, which is committed. |
| `packages/react` | `@halogenhq/react`, the React renderer, which builds into `crates/halogen/dist`. |
| `examples/demo` | The Forge, the reference app, which the feature and end-to-end tests run against. |
| `docs/roadmap` | The roadmap, the specification of each phase, and the decisions behind them. |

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
- **No database driver.** The `halogen` crate builds without one: the database code lives in what its macros generate in the host crate.
- **Compile-fail tests** live in `crates/*/tests/ui` and run with `cargo test -p halogen -p halogen-macros --test ui`.
- **Generated files.** When you change the schema types, `cargo test -p halogen-schema` regenerates `packages/react/src/types/schema.gen.ts`, and `cargo test -p halogen --test corpus` regenerates the schema corpus that the renderer is tested against (see [The schema](version-support.md#the-schema)).
- **Laravel for Rust.** Halogen depends on `laravel-rust` with a caret requirement, and CI tests the oldest supported release, the latest one and the framework's `0.x` branch. Use only its documented API, never a `#[doc(hidden)]` or `__`-prefixed item.

## The frontend

Node is needed only to change `packages/react`. Rebuild the bundle and commit `crates/halogen/dist` with your change, since CI fails when the two drift apart:

```shell
cd packages/react
npm ci
npm run check
npm run types:check
npm test
npm run build
```

## The reference app

[The Forge](https://github.com/halogenhq/halogen/blob/main/examples/demo/README.md) is a software magazine whose newsroom, events and audience use every feature where the domain needs it, never in a model, field or resource that exists only to show it. Its README has the seeded logins, the layout and the coverage map; a change that adds, moves or removes a feature updates the map in the same commit.

To try a change in the browser, serve The Forge after `migrate:fresh --seed` on a port of its own, and log in as `test@example.com`, the admin, or as the staff member of another role. Its end-to-end scenarios run on that seed in any order.

Write a feature's HTTP tests in the demo, among the tests of the domain area where the feature lives, and unit tests for pure logic in the crates.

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
- **Commits** hold one logical change each, with an imperative subject.

[`AGENTS.md`](https://github.com/halogenhq/halogen/blob/main/AGENTS.md) and [`docs/roadmap/decisions.md`](https://github.com/halogenhq/halogen/blob/main/docs/roadmap/decisions.md) record the conventions and the decisions behind them.
