# Halogen for Laravel Rust

What is particular to the Rust implementation. The [root guide](../AGENTS.md) holds everything that the languages share and applies here too. Run Cargo in this directory, the Cargo workspace.

## Layout

| Path | Contents |
|---|---|
| `halogen` | Panel, resources, builders, HTTP layer, console commands, the assistant and its screens (`assistant`, `screens`), the development server (`dev_mcp`, behind the `dev-mcp` feature) and the test kit (`halogen::testing`). `resources/agents` holds the skills that it ships, and `docs` CI's copy of the docs, which `dev_mcp` reads |
| `halogen-schema` | The wire's serde types |
| `halogen-macros` | `#[halogen::resource]`, `#[halogen::page]` and the derives |
| `halogen-react`, `halogen-vue`, `halogen-svelte` | A crate for each renderer, with its bundle in `dist/` and its generator stubs in `stubs/`. A panel selects one with `.renderer::<React>()` |
| `examples/demo` | The Forge, the reference application, with its Headline notice plugin and the benchmark. It reads what every Forge shares from [`examples/forge`](../examples/forge/README.md) |
| `examples/shop` | Shop, the guide's application. `docs/*` are crates of their own that hold the samples of the docs, one for each section |
| `../plugins/*/rust` | The [official plugins](../AGENTS.md#the-official-plugins)' crates, members of this workspace |

## Commands

| Area | Command |
|---|---|
| Format and lints | `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo doc --no-deps -p halogen -p halogen-schema -p halogen-macros -p halogen-react -p halogen-vue -p halogen-svelte --features halogen/search,halogen/testing,laravel-rust/database-postgres`, `cargo machete . ../plugins`, `cargo deny check` |
| Tests | `cargo test -p halogen --test parity`, `cargo test -p halogen-schema --test contract` for the contract, or any crate's. CI runs them with cargo-nextest. The compile-fail cases expect the errors of the toolchain that `rust-toolchain.toml` pins |
| The Forge | `DATABASE_URL=postgres://.. cargo test -p halogen-demo --test posts`, one test crate for each area, and `--test conformance` for the HTTP cases. Another engine takes its feature (`--no-default-features --features mysql` or `sqlite`) |
| A plugin | `cargo test -p halogen-tags`, on SQLite or on `DATABASE_URL` |
| Shop and the docs' samples | `cargo test -p halogen-shop` and `cargo test --manifest-path examples/shop/docs/<section>/Cargo.toml` |

Before a push that changes a crate, run `cargo fmt --all`, and `cargo clippy -p <crate> --all-targets -- -D warnings` in place of `cargo check`, which costs the same.

A pull request runs the tests on PostgreSQL. The night runs them on the other engines, and checks the crates on their oldest toolchain and as packages.

## Rules

- **Find the framework's docs** for the resolved version with `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`. Read the source under `~/.cargo/registry/src/index.crates.io-*/laravel-rust*/`.
- **Never use a `#[doc(hidden)]` or `__`-prefixed item from laravel-rust.** They are its internals.
- **Require Laravel by caret.** `main` builds on `laravel-rust = "0.7.0"`, which `rust/Cargo.toml` patches with a commit of `0.x` until Laravel 1.0 is tagged.
- **Mount the panel with `routing().routes()`.** It carries Halogen's own middleware stack.
- **Leave the database driver to a feature** of the host: `database-postgres`, `database-mysql` or `database-sqlite`. Have the macros generate database code in the host crate.

## Names

| A setter takes | Name |
|---|---|
| A fixed value, or nothing for a flag | `x(value)`, `x()` |
| Nothing, to turn off a default | `without_x()` |
| An `Operation` | `x_on` |
| An expression, evaluated in the browser and on the server | `x_when` |
| A closure, run on the server | `x_with` |
| A policy's ability | `x_for` |
| A container's size | `x_from` |

- Name a callback `on_x`, `before_x` or `after_x`.
- Use `new` or a named constructor such as `TextColumn::computed`. Reserve `with_` for constructors.
- Take typed arguments as in `TextInput::new(Post::title)` and `hidden_on(Operation::Edit)`. Identify an action by type, as in a field's `suffix_action::<Publish>()` (D26).
- Prefix a boxed trait object's name with `Box`.
- Implement resource hooks as methods of `ResourceHooks`.

## Code style

- Write idiomatic Rust with `max_width = 120`.
- Tell a missing prop from an explicit `null` with `Option<Option<T>>` and `double_option`.

## Skills

Load `writing-halogen-rust-packages` for work in `halogen` and its renderers' crates: provider, routes, middleware, Inertia, assets and accounts.

`.agents/skills` copies the skills of `laravel/rust`'s `v0.7.0`, `6f13e0f7ab4a0382e915c1e3bc6dbfe2dda8f546`: `writing-laravel-rust-apps`, `testing-laravel-rust-apps`, `upgrading-laravel-rust`, `ai-sdk`, `database-and-models`, `validation-and-input`, `auth-and-authorization`, `inertia-frontend` and `queues-and-workflows`.
