# P9: Relation managers

- **Milestone:** M3
- **Status:** review
- **Depends on:** P8, P22

| Task | Scope | Status |
|---|---|---|
| T9.1 | `#[halogen::relation_manager(relationship = User::posts)]`:<br>- `table()` and `form()` scoped to the owner record, with the owner key filled in automatically;<br>- the owner is authorized (`update` on edit, `view` on View), the related resource's policies and `query` scope apply;<br>- `AttachAction`, `DetachAction`, `AssociateAction` and `DissociateAction`;<br>- the `relationship = User::posts` argument is the relation-typed form (D21);<br>- **lazy by default (D33):** manager tables are sent as `inertia::optional(..)` (`REG/inertia-laravel-rust-0.1.1/src/props/mod.rs:317`) and rendered in `<WhenVisible>` with a Skeleton fallback (`LR/docs/inertia.md:301-320`). Every partial reload re-checks the owner's authorization, the related resource's authorization and the `query` scope. `RelationManager::eager()` opts out, and a deep link to a manager tab forces the load | done |
| T9.2 | React:<br>- tabs under the edit form, each with an embedded data table and a create/edit modal;<br>- table state lives in a namespaced query string (`posts[page]`) through a namespaced `TableQuery::parse`, which P11 table widgets reuse;<br>- managers are read-only on the View page | done |
| T9.3 | `make:halogen-relation-manager User posts --generate` | done |

## Acceptance

- The demo user edit page manages that user's posts, including attaching and detaching tags.
- An owner the user can't update gets 403.
- A related record outside the related resource's scope is invisible.
- A manager's table is absent from the first response and loads when its tab becomes visible. A partial reload by a user who has lost access to the owner gets 403.
