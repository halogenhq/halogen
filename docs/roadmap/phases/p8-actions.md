# P8: Actions and modals

- **Milestone:** M2
- **Status:** todo
- **Depends on:** P7
- **Effort:** 4–5 d
- **Branch:** `phase/P8`
- **Mode:** two lanes

## Tasks

| Task | Scope | Status |
|---|---|---|
| T8.1 | The action API. `Action::new("publish")` takes a label, icon, color, `requires_confirmation()`, an optional `form([...])` for modal input, `visible(\|record\| …)`, an authorization ability, and an async handler `\|record, input\| …`. Kinds: header actions on the list and edit pages, row actions, bulk actions (`BulkAction`, which replaces the T4.3 special case with the same module pattern). Routes go to a resource module `http/handlers/action_runs.rs` with action `store`. | todo |
| T8.2 | React side: a modal with an embedded form renderer, confirmation dialog, loading state, toast result, and redirect or refresh. | todo |

## Acceptance

Demo actions work end to end, covered by tests:
- "Publish" (a row action with confirmation);
- "Change author" (a modal with a relation select);
- "Publish selected" (a bulk action).

## Additions from the parity research

Effort grows from 4–5 d to about 8 d, split into T8.1–T8.6. The full list is in `docs/research/filament-parity-2026-12-02.md`, section 5. In summary:

- **Builders and schema:**
  - builders target the R2 keys `record_actions`, `toolbar_actions` and `header_actions`;
  - `Action::schema([..])` replaces `form`, with a typed `#[derive(halogen::Input)]` modal input.
- **Action behaviour:**
  - `.url(..)` with a scheme allow-list;
  - modal props and `slide_over()`;
  - `ActionGroup` and `BulkActionGroup`;
  - `.button()`, `.link()`, `.icon_button()` and `.tooltip()`;
  - `.disabled(..)` and authorization tooltips;
  - availability per record.
- **Built-in actions:**
  - `EditAction`, `ViewAction`, `DeleteAction` and `DeleteBulkAction`;
  - `DeleteAction` is the default header action on the Edit page;
  - bulk actions authorize each record by default and end with a `BulkOutcome` toast;
  - `.rate_limit(n)`.
- **Results:** `ActionResult { notification, redirect }` uses the typed `Notification`.
