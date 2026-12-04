# P19: Docs and agent skill

- **Status:** review
- **Effort:** about 6 d (estimate)
- **Source:** `docs/research/filament-parity-2026-12-02.md` (section 5, P19); `docs/research/rust-first-differentiators-2026-12-02.md` (agent skill, version-matched docs)

- **Milestone:** M4
- **Depends on:** P18
- **Priority:** must-v1. T19.2 may slip to should-v1 if the gate slips.
- **Goal:** complete docs whose examples compile, shipped inside the crate so every installed version has matching docs, and a bundled agent skill that lets coding agents translate Filament PHP into Halogen Rust.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T19.1 | **Docs.** The docs are Markdown in `crates/halogen/docs/`, absorbing today's `docs/getting-started.md` and `docs/testing.md`. Pages:<br>- installation, resources, and one page each for fields, columns, filters, actions and entries;<br>- panel configuration, security (from T36.1), testing, deployment (no asset step, nothing to cache), upgrade, version support, contributing and plugins;<br>- a positioning page against Filament 6 and its inertia-pages branch, with citations. It first compares the unaudited `laravel-rust-admin` 0.1.1 crate. P38's benchmark numbers are added when T38.2 lands.<br>Every example compiles as a doctest or under `examples/`. | `crates/halogen/docs/**`, `docs/getting-started.md`, `docs/testing.md` | done |
| T19.2 | **Agent skill and version-matched docs.** See the notes below. | `crates/halogen/Cargo.toml` (`include`), `crates/halogen/resources/agents/halogen/**` (new), `crates/halogen/src/console/install.rs` | done |

**T19.2 notes**
- **Bundled docs:** the halogen crate ships its Markdown docs (`include = ["/docs"]`).
- **Install flag:** `halogen:install --agents` writes `.agents/skills/halogen/SKILL.md` and a `docs-path.sh` that resolves the docs for the locked halogen version. This mirrors the framework's own skill (`REG/laravel-rust-0.1.4/docs/development.md:156-190`).
- **Translation table:** the skill translates Filament PHP into Halogen:

  | Filament | Halogen |
  |---|---|
  | `make()` | `new()` |
  | string columns | `Post::title` |
  | `form()` / `->form()` | `schema()` |
  | `actions()` | `record_actions` |
  | `callAction('x')` | `call_action::<X>()` |

- **Compiled examples:** every code sample in the skill is a doctest.

**As built**
- **Doctests:** the guide, the READMEs and the agent skill compile as doctests of `examples/demo` (`src/docs.rs`), against The Forge's models: their samples declare `#[model]`s and `#[halogen::resource]`s, which need laravel-rust's `database` feature with a driver, and `halogen` builds without one. `cargo test -p halogen-demo --doc` runs them, as does `cargo test --workspace`, and `crates/halogen/tests/docs.rs` checks that every page is listed.
- **Positioning:** Filament's `feat/inertia-pages` pull request closed unmerged on 2026-12-02, and its branch is gone, so the page cites the branch at its last commit and the discussion that followed. The benchmark section waits for T38.2, which owns it.

**Acceptance**
- Every docs code sample compiles in CI (doctests or `examples/`), and internal links resolve.
- The examples come from the demo's domain, and each row of the coverage map in `examples/demo/README.md` links its docs page.
- The skill's doctests pass, and `halogen:install --agents` writes the skill and a `docs-path.sh` that finds the bundled docs.
- The positioning page cites its sources for every claim about Filament.
