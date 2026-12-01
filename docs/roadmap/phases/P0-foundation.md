# P0: Foundation

- **Milestone:** M1 (v0.1.0)
- **Status:** in progress
- **Depends on:** nothing
- **Effort:** 3–4 d
- **Branch:** `phase/P0`
- **Mode:** wave 1 runs three lanes in parallel. They own disjoint files. D2–D5 are already decided in `docs/roadmap/decisions.md`.

## Goal

Make every later phase self-contained and de-risk the typed write path:
- agents need a host app inside the repo and a CI with Postgres;
- the S4 spike decides how macro-generated code writes models;
- the open decisions get recorded.

## Wave 1

### T0.1 Demo host app in the repo: review (merged; integration checks not confirmed: demo Postgres feature tests fail locally, no postgres role, and no CI result available)

- **Owns:** `examples/demo/**`, root `Cargo.toml` (workspace members), `.github/workflows/tests.yml`
- **Do:**
  - Create `examples/demo` from the Laravel for Rust skeleton. Copy `~/Workspaces/laravel-rust` without `target`, `node_modules`, `.env` and `.git`.
  - Strip the welcome page's Vite assets so the app needs no Node. Mount `halogen::Panel` with a path dependency, as the host spike does (`src/admin`, `src/policies/admin.rs`, `tests/admin.rs`).
  - Add the app to the workspace.
  - Commit `.env.example`, with `DATABASE_URL` read from the environment.
  - Add a Postgres service to CI and run `cargo test -p demo`.
- **Acceptance:**
  - `cargo test --workspace` runs the 13 admin feature tests from the spike against `examples/demo`.
  - `cargo check -p halogen` still builds alone, without a database driver; CI checks this too.
  - CI passes on all three laravel-rust variants.
- **Verify:** `DATABASE_URL=postgres://…/halogen_demo cargo test --workspace`

### T0.2 Spike S4: typed write path: review (merged; integration checks not confirmed: demo Postgres feature tests fail locally, no postgres role, and no CI result available)

- **Owns:** `docs/spike/S4-typed-writes.md`, scratch code only
- **Question:** how can code generated for `#[halogen::resource]` create and update a model from validated form input so that model hooks and events still run, without `#[doc(hidden)]` APIs?
- **Options to prove or refute with compiling code against laravel-rust 0.1.x:**
  1. The macro reads the body of `fn form()` for `XField::make(Model::column)` calls and generates a `#[laravel::input(fills = Model)]` struct. The column types have to be named somehow, for example through a helper trait on `Column<M, T>`.
  2. Typed public assignments, if they exist (`Model::query().update(...)`, `record.update().set(...)`), plus an equivalent for create.
  3. Per-field closures that capture `Column<M, T>` and decode JSON into `T`, then write through a public typed API.
  4. Fallback: upstream PR U1 (public `create().set(Column, value)`). Draft the PR text.
- **Acceptance:** a written decision that includes:
  - a minimal compiling example for create and update that keeps hooks and events (shown by a test with a model hook);
  - the limitations;
  - whether U1 is required.
- **Verify:** the scratch crate's tests pass.

### T0.3 D1: TypeScript generation (lane C): review (merged; integration checks not confirmed: demo Postgres feature tests fail locally, no postgres role, and no CI result available)

- **Owns:** the D1 section of `docs/roadmap/decisions.md`, scratch code only
- **Do:** in a scratch crate, try `ts-rs` and `specta` (latest stable releases) on types shaped like the planned schema:
  - an open component (`{ component: String, #[serde(flatten)] props: Map }`);
  - a `#[serde(tag = "op")]` enum;
  - `Option` fields with `skip_serializing_if`;
  - `rename_all = "camelCase"`;
  - a `BTreeMap<String, String>`.
  Generate TypeScript with each and type-check it with `tsc --strict`.
- **Acceptance:** D1 is recorded with the generated TS from both tools, the problems found, and the choice.

## Out of scope

Any new user-facing feature.
