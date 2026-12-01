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
| T8.1 | The action API. `Action::make("publish")` takes a label, icon, color, `requires_confirmation()`, an optional `form([...])` for modal input, `visible(\|record\| …)`, an authorization ability, and an async handler `\|record, input\| …`. Kinds: header actions on the list and edit pages, row actions, bulk actions (`BulkAction`, which replaces the T4.3 special case with the same module pattern). Routes go to a resource module `http/handlers/action_runs.rs` with action `store`. | todo |
| T8.2 | React side: a modal with an embedded form renderer, confirmation dialog, loading state, toast result, and redirect or refresh. | todo |

## Acceptance

Demo actions work end to end, covered by tests:
- "Publish" (a row action with confirmation);
- "Change author" (a modal with a relation select);
- "Publish selected" (a bulk action).
