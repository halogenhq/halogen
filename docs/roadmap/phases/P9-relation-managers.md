# P9: Relation managers

- **Milestone:** M2
- **Status:** todo
- **Depends on:** P8
- **Effort:** 3–4 d
- **Branch:** `phase/P9`
- **Mode:** two lanes

## Tasks

| Task | Scope | Status |
|---|---|---|
| T9.1 | `#[halogen::relation_manager(relationship = User::posts)]`, with a `table()` and a `form()` scoped to the parent record. The parent key is filled automatically. Policies are checked on the related model. | todo |
| T9.2 | React: tabs under the edit form with an embedded data table and a create/edit modal. The table state lives in a query-string namespace (`posts[page]`). | todo |

## Acceptance

The demo user edit page manages that user's posts.
