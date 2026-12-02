# P36: Release hardening: docs, CI gates, frontend tests, generators

- **Status:** todo
- **Effort:** 5 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M4
- **Depends on:** P35
- **Priority:** must-v1 (SECURITY.md, E2E in CI, Vitest, security guide); should-v1 (the rest)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T36.1 | Root `SECURITY.md`; `docs/version-support-policy.md`; `docs/security.md` covering the compile-time policies, panel defaults, projection, history encryption, CSRF and throttle, bulk caps, upload tokens, and formula injection (structure after `F5/docs/09-advanced/06-security.md`). | `SECURITY.md`, `docs/security.md`, `docs/version-support-policy.md` | todo |
| T36.2 | CI: `rust-version` in `[workspace.package]`; `cargo deny` or `cargo audit`; `npm audit`; `#![warn(missing_docs)]` with `RUSTDOCFLAGS=-D warnings cargo doc`; a Playwright `@playwright/test` package running the demo against Postgres with axe (today `examples/demo/e2e/posts-table.mjs` is not in CI); Vitest plus RTL in `assets.yml`. | `Cargo.toml`, `.github/workflows/{tests,assets}.yml`, `examples/demo/e2e/**`, `packages/react/package.json` | todo |
| T36.3 | Generators:<br>- `make:halogen-user` (`--name`, `--email`, `--password` hidden prompt, `--verified`; host-generated so `halogen` stays driver-free);<br>- `make:halogen-resource` gets `-G`/`-F` short flags, `--record-title-attribute`, `--view`, and a model prompt (`LR/docs/console.md:325-414`);<br>- the generated policy prints an allow-all warning;<br>- the CSP nonce meta in `app.html`, passed to `<ThemeProvider nonce>`;<br>- a URL scheme allow-list shared by URL actions, record URLs and entries. | `crates/halogen/src/console/**`, `crates/halogen/resources/views/app.html`, `packages/react/src/app.tsx`, `crates/halogen/src/url.rs` (new) | todo |

**Acceptance:** CI fails on an advisory, a missing doc or an axe violation; `make:halogen-user` creates a user who can log in; a `javascript:` record URL is rejected in Rust and in Vitest.
