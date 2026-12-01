# P10: Test helpers

- **Milestone:** M2
- **Status:** todo
- **Depends on:** P5
- **Effort:** 1–2 d
- **Branch:** `phase/P10`
- **Mode:** one lane

## Tasks

| Task | Scope | Status |
|---|---|---|
| T10.1 | `halogen::testing`: an `AssertableHalogenPage` built on `assert_inertia()` that does not require the component to exist in the host's `resources/js/pages`. Methods: `.resource("posts")`, `.has_record(key)`, `.has_column("title")`, `.form_has_field("title")`, `.toast("success", "Saved.")`. Plus request helpers: `app.halogen().index::<PostResource>()`, `.store(json)` and so on, following laravel-rust's testing style. | todo |

## Acceptance

The demo tests are rewritten with the helpers, and the docs gain a "Testing" page.
