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

## Additions from the parity research

Rename the helpers to Filament's assertion names (R3.3):

| Before | After |
|---|---|
| `has_record` | `assert_can_see_table_records` |
| `missing_record` | `assert_can_not_see_table_records` |
| `has_column` | `assert_table_column_exists` |
| `form_has_field` | `assert_form_field_exists` |
| `toast` | `assert_notified(Status, ..)` |

New helpers to add:
- `assert_table_filter_exists`, `assert_form_field_hidden`, `assert_form_field_is_disabled`, `assert_has_form_errors` and `assert_has_no_form_errors`;
- forbidden assertions per ability;
- action helpers, after P8;
- notification helpers, after P13.
