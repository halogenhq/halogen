# P10: Test helpers

- **Milestone:** M3
- **Status:** in progress
- **Depends on:** P5; T10.2 depends on R3

`halogen::testing` lets host apps test panels with Filament's assertion vocabulary in Rust form (D10), on top of laravel-rust's `assert_inertia()`.

| Task | Scope | Status |
|---|---|---|
| T10.1 | `AssertableHalogenPage`:<br>- built on `assert_inertia()`, without requiring the component to exist in the host's `resources/js/pages`;<br>- request helpers `app.halogen().index::<PostResource>()`, `.store(json)` and the rest;<br>- a testing guide | review |
| T10.2 | Assertions use Filament's names, renamed in R3.3:<br>- `assert_can_see_table_records`, `assert_can_not_see_table_records`, `assert_count_table_records`;<br>- `assert_table_column_exists`, `assert_table_filter_exists`;<br>- `assert_form_field_exists`, `assert_form_field_hidden`, `assert_form_field_is_disabled`;<br>- `assert_has_form_errors`, `assert_has_no_form_errors`;<br>- `assert_notified(Status, ..)`, forbidden assertions per ability;<br>- request helpers `.search()`, `.sort()`, `.filter()` | todo |
| T10.3 | Action helpers (`call_action`, `call_bulk_action`, `assert_record_action_visible`/`hidden`) after P8, and `assert_database_notification_sent` after P13 | todo |

## Acceptance

The demo tests use the helpers, and the testing guide documents them.
