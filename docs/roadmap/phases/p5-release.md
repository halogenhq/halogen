# P5: Generator, install command, docs, release 0.1.0

- **Milestone:** M1
- **Status:** done (2026-12-02). The local `v0.1.0` tag marks milestone M1. It is not a release: nothing is published until the release gate (D8).
- **Depends on:** P3, P4
- **Effort:** 4–6 d
- **Branch:** `phase/P5`
- **Mode:** three lanes in wave 1, then a maintainer-driven release step

## Wave 1

### T5.1 `make:halogen-resource` (lane A): done

- **Owns:** `crates/halogen/src/console/**`
- **Do:**
  - Add `#[laravel::console::command("make:halogen-resource")]` with `{model} --generate`. It writes `src/admin/resources/<plural>.rs` and registers the resource in `src/admin/mod.rs`.
  - With `--generate`, choose fields and columns from the model's own struct, parsed with `syn` from `src/models/<model>.rs`. `halogen` has no database feature, so it can't use `conn.schema()`, and the struct already gives exact Rust types.
    - `String` → `TextInput`, `bool` → `Toggle`, `Timestamp` → `DateTimePicker`, `*_id` with a matching model → `Select::relationship`.
    - Skip `#[serde(skip)]`, `PasswordHash` and token fields.
  - The generated code uses `#[halogen::resource]` and `new` constructors (D7). If the model lacks a `halogen::columns!(Model);` line, the command adds it or prints it.
  - Never overwrite without `--force`.
- **Acceptance:** run in `examples/demo` for a new `Tag` model, the generated resource compiles and passes a smoke test.

### T5.2 `halogen:install` (lane B): done

- **Owns:** `crates/halogen/src/console/install.rs`
- **Do:** scaffold `src/admin/mod.rs` (the panel), `src/policies/admin.rs` (`AdminPolicy::view_panel`), and the provider line in `src/app.rs`, or print the exact snippet when the file can't be edited safely. The command is idempotent.
- **Acceptance:** a fresh skeleton runs `halogen:install`, `make:halogen-resource User --generate` and `cargo run`, and has a working panel.

### T5.3 README and getting started (lane C): done

- **Owns:** `README.md`, `crates/*/README.md`, `docs/getting-started.md`
- **Do:** cover install, panel and policy, the first resource, fields and columns available in v0.1, customisation limits, the versioning policy (caret on laravel-rust, schema `v`), and contributing (Node only for `packages/react`).
- **Acceptance:** a newcomer follows only the README and gets a working panel. Verify this by running the steps in a scratch copy of the skeleton.

## Wave 2: release preparation: done

- Bump to `0.1.0`.
- Write `CHANGELOG.md`.
- Run `cargo package` for schema, macros and halogen, in that order. It must pass with `--locked`.
- Tag `v0.1.0` locally.
- Prepare `@halogenhq/react` `0.1.0` with `npm pack --dry-run`.
- Do **not** publish or push. D8 later moved publishing behind the release gate, so this step stopped at the local tag. When the gate opens, the crates publish in the order schema → macros → halogen.
