# P38: Realtime tables and performance evidence

- **Status:** todo
- **Effort:** 4 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M4
- **Depends on:** P25, P13
- **Priority:** should-v1

| Task | Scope | Owns | Status |
|---|---|---|---|
| T38.1 | `Table::live_on::<PostSaved>()`: records become `.live(inertia::on(..))`, refreshing over broadcasting (`REG/laravel-rust-http-0.1.2/src/inertia/mod.rs:565-596`; `REG/inertia-laravel-rust-0.1.1/src/props/prop.rs:285`). Something Livewire Filament 6 lacks. | `crates/halogen/src/table/mod.rs`, `crates/halogen-macros/src/resource.rs` | todo |
| T38.2 | A benchmark harness in `examples/demo`: p50/p99 latency and memory for index at 10k and 1M rows (search, sort, filter), store and bulk delete, plus bundle size and payload per visit. Runs in CI as non-blocking; P19 publishes the numbers. | `examples/demo/benches/**`, `.github/workflows/bench.yml` | todo |

**Acceptance:** a second browser sees a new post without polling; the benchmark numbers are committed in a report artifact.
