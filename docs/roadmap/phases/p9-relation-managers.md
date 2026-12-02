# P9: Relation managers

- **Milestone:** M3
- **Status:** todo
- **Depends on:** P8, P22

| Task | Scope | Status |
|---|---|---|
| T9.1 | `#[halogen::relation_manager(relationship = User::posts)]`:<br>- `table()` and `form()` scoped to the owner record, with the owner key filled in automatically;<br>- the owner is authorized (`update` on edit, `view` on View), the related resource's policies and `query` scope apply;<br>- `AttachAction`, `DetachAction`, `AssociateAction` and `DissociateAction` | todo |
| T9.2 | React:<br>- tabs under the edit form, each with an embedded data table and a create/edit modal;<br>- table state lives in a namespaced query string (`posts[page]`) through a namespaced `TableQuery::parse`, which P11 table widgets reuse;<br>- managers are read-only on the View page | todo |
| T9.3 | `make:halogen-relation-manager User posts --generate` | todo |

## Acceptance

- The demo user edit page manages that user's posts, including attaching and detaching tags.
- An owner the user can't update gets 403.
- A related record outside the related resource's scope is invisible.
