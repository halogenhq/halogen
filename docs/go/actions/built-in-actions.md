---
title: Built-in actions
description: Look up built-in actions, their placements and policy checks, and configure copying, modal presentation or replacement writes.
type: reference
related:
  - actions/placing-actions
  - resources/soft-deletes
  - resources/relation-managers
  - testing/actions
prerequisites:
  - actions
filament: Actions
---

Add a built-in action to an [action list](placing-actions.md) to reuse the resource's forms, policies and write path for a common record operation.

## The actions

| Constructor | Placement and result | Ability |
|---|---|---|
| `action.NewEditAction()` | Rows and View headers; Edit page or supported edit modal | `Update` |
| `action.NewViewAction()` | Rows and Edit headers; View page or read-only modal | `View`, falling back to `Update` |
| `action.NewDeleteAction()` | Record placements; delete and return to the list | `Delete` |
| `action.NewDeleteBulkAction()` | Selection bar; delete and clear the selection | `Delete` per record |
| `action.NewReplicateAction()` | Record placements; create a validated copy | `Create` |
| `action.NewRestoreAction()`, `NewRestoreBulkAction()` | Trashed records; restore | `Restore` |
| `action.NewForceDeleteAction()`, `NewForceDeleteBulkAction()` | Trashed records; delete permanently | `ForceDelete` |
| `accounts.NewImpersonateAction()` | User records; start impersonation | `accounts.HasImpersonation` |
| `action.NewSaveSectionAction()` | Edit section footer; save its fields | `Update` |
| `action.NewExportAction()`, `NewExportBulkAction()` | Header, toolbar or selection; export | `ViewAny`, then `Export` |
| `action.NewImportAction()` | Header or toolbar; import | `Import`, falling back to `Create` |
| `action.NewCreateAction()` | Relation header; create a related record | `Create` |
| `action.NewAttachAction()`, `NewDetachAction()`, `NewDetachBulkAction()` | Many-to-many manager; change links | Related `Update` |
| `action.NewAssociateAction()`, `NewDissociateAction()`, `NewDissociateBulkAction()` | Foreign-key manager; change the owner | Related `Update` |

The constructors live in `halogenhq.dev/halogen/action`, except `NewImpersonateAction`, which lives in `halogenhq.dev/halogen/accounts` with the other account features.

## Adjust a built-in action

Chain a built-in's own setters where you list it. This menu reads an order in a large slide-over, edits it on its page and renames the delete command:

::include[../../../go/examples/shop/docs/actions/built-in-actions/admin/orders.go#actions/built-in-actions/1]{meta='title="admin/orders.go"'}

`InModal` on `ViewAction` opens a read-only modal even when the resource has a View page. Simple resources and [relation managers](../../resources/relation-managers.md) edit in modals, and a regular resource's Edit trigger navigates to its Edit page.

## Copy a record

Replication starts with the form's values that a create writes. Leave out fields with `ExcludedAttributes`, and change the copy's data with `MutateRecordDataFunc` to give the copy its own unique keys:

::include[../../../go/examples/shop/docs/actions/built-in-actions/admin/products.go#actions/built-in-actions/2]{meta='title="admin/products.go"'}

- Passwords start blank.
- The create policy, form validation, hooks and transaction apply.
- An invalid copy returns `422` without writing, so a second copy of the same product, whose variant slug the first copy holds, writes nothing.
- A successful copy emits `RecordCreated` and opens its Edit page, or the page of it that the user may open.
- A plugin's [related value](../plugins/reference.md#related-values) that copies itself, such as a media collection's files, goes to the copy unless `ExcludedAttributes` names its field beside the columns, as `&p.Photos` names a media field. The boot refuses a field that no related value of the form keeps.

The copy options are `ReplicateAction`'s alone, and each takes functions over the resource's model: a function over another model stops the boot.

## Replace a built-in action's write

| Setter | Receives | Replaces |
|---|---|---|
| `CreateAction.CreateFunc` | The context and the filled record, and returns the created one | Creation from a relation header |
| `EditAction.SaveFunc` | The context, the stored record and the form's `db.Values` | A supported modal save |
| `DeleteAction.DeleteFunc` | The context and the record | Delete at that placement |

Each returns an `error`. Authorization, validation, version checks, hooks, transactions and events still surround them. `SaveFunc` on an Edit action whose resource opens an Edit page stops the boot, since only a modal saves through the action. [Replace a resource's writes](../../resources/lifecycle-hooks.md#replacing-writes) covers the Edit page's save.

## Soft deletes

Name the resource's trash column with `SoftDeletes` and add its trash filter before you offer Restore and Force delete. The policy sets their abilities, and [Delete, trash and restore records](../../resources/soft-deletes.md) lists the boot errors. A soft delete offers **Restore** without asking for confirmation. A permanent delete asks for confirmation and reports **Deleted permanently.**

## Testing

Call a built-in by name with `halogentest.CallAction(browser, record, "replicate", nil)`, where the record is the page's path, such as `/admin/products/aria-wireless-headphones`. Run it as a user whom the policy allows and as one whom it denies, and read the stored records back after a delete or a restore. [Test actions](../testing/actions.md) gives the request assertions.

## See also

- How-to: [Place actions on pages](placing-actions.md)
- How-to: [Delete, trash and restore records](../../resources/soft-deletes.md)
- How-to: [Let users undo](undo.md)
- How-to: [Manage related records](../../resources/relation-managers.md)
- Explanation: [The life of a write](../concepts/writes.md)
