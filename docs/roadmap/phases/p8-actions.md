# P8: Actions and modals

- **Milestone:** M3
- **Status:** todo
- **Depends on:** P7, R2
- **Effort:** about 8 d

Builders target the R2 schema keys `record_actions`, `toolbar_actions` and `header_actions`, which use the Filament 6.x names (D10). The full source list is in `docs/research/filament-parity-2026-12-02.md`, section 5.

| Task | Scope | Status |
|---|---|---|
| T8.1 | Action API:<br>- `Action::new("publish")` with label, icon, color and `requires_confirmation()`;<br>- `Action::schema([..])` for modal input, typed through `#[derive(halogen::Input)]`;<br>- `.visible(..)` and `.disabled(..)` per record;<br>- authorization through a policy ability, with authorization tooltips;<br>- an async handler returning `ActionResult { notification, redirect }`;<br>- routes go to `http/handlers/action_runs.rs` (`store`). | todo |
| T8.2 | Modals:<br>- props: `modal_heading`, `modal_description`, `modal_submit_action_label`, `modal_icon`, `modal_width`;<br>- `slide_over()`;<br>- a confirmation dialog;<br>- loading and result states. | todo |
| T8.3 | Presentation and grouping:<br>- `.button()`, `.link()`, `.icon_button()` and `.tooltip()`;<br>- `ActionGroup` and `BulkActionGroup`, so the row menu becomes schema-driven;<br>- `.url(..)` with a scheme allow-list, and `open_url_in_new_tab()`. | todo |
| T8.4 | Bulk actions:<br>- `BulkAction` authorizes each record by default;<br>- results come back as a `BulkOutcome` summary toast;<br>- records are processed in chunks;<br>- `deselect_records_after_completion()`. | todo |
| T8.5 | Built-in actions:<br>- `EditAction`, `ViewAction` (`in_modal()`), `DeleteAction` and `DeleteBulkAction`;<br>- `DeleteAction` is the default header action on the Edit page;<br>- per-record availability is sent as `recordActions: { [key]: [..] }`. | todo |
| T8.6 | `.rate_limit(n)` through the framework limiter. `halogen::Color` moves up from `table::columns`. | todo |

## Acceptance

- Demo actions work end to end:
  - "Publish", a row action with confirmation;
  - "Change author", a modal with a relationship select;
  - "Publish selected", a bulk action with one record denied.
- An action is hidden on records where its policy denies, and a forced request gets 403.
- A rate-limited action returns 429 with a toast.
