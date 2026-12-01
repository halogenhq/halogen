# Week-0 spike (2026-12-02)

Host: the Laravel for Rust skeleton (laravel-rust 0.1.2, Postgres), branch `halogen-spike`.

| Spike | Result | Evidence |
|---|---|---|
| S1: `/admin` with its own session/CSRF/auth + Inertia stack, host pages untouched | GO | Host `tests/admin.rs` (guest redirect, 401 JSON, 409 on version mismatch, host page has no Halogen props, 419 cross-site, shared session); curl XSRF round trip on a live server |
| S2: prebuilt React bundle via `embed!("dist")`, no Node on the host | GO | Served at `/vendor/halogen/*`; headless Chromium E2E with Node removed from `PATH`: login, validation errors, SPA nav, CRUD, search, policy 403, no Vite requests |
| S3: hand-written `DynResource` for `User` | GO | `tests/admin.rs`: search/sort/filter/paginate from the query string, `Rules` validation (redirect-back error bag and 422 JSON), unique ignore on update, hashed password, policy-denied self-delete |

## Key constraints found

- Register panel routes with `routing().routes()`, never `web()`: two nested Inertia middlewares cause a 409 reload loop.
- laravel-rust's `database` feature without a driver feature does not compile, so database code belongs in macro-generated host code, not in the `halogen` crate.
- Packages cannot mark auth pages (`Registrar::auth` is `pub(crate)`), so Halogen ships its own redirect-to-login middleware.
- `assert_inertia().component()` checks the host's `resources/js/pages`, so Halogen needs its own test helpers.
- Docs live at `raw.githubusercontent.com/laravel/rust-framework/0.x/docs/*.md` (the laravel.com `.md` TOC is a 404).

The reports below were written by research agents reading laravel-rust 0.1.2 source and docs. `critique.md` cross-checks them; it references a throwaway probe crate that no longer exists.
