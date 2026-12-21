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

Add a built-in type to an [action list](placing-actions.md) to reuse the resource's policy, form and write handling at that placement.

## The actions

| Action or registration | Where it runs and what it does | Access check |
|---|---|---|
| `EditAction` | Open the editor from a row or View header. Simple resources and managers can edit in a modal. | `update` |
| `ViewAction` | Read a record from a row or Edit header, on a page or in a modal. | `view` or its fallback `update` |
| `DeleteAction` | Delete one record and return to the list. | `delete` |
| `DeleteBulkAction` | Delete selected records and clear the selection. | `delete` per record |
| `ReplicateAction` | Create a copy from a record. | `create` |
| `RestoreAction`, `RestoreBulkAction` | Bring back one or more trashed records. | `restore` |
| `ForceDeleteAction`, `ForceDeleteBulkAction` | Permanently remove trashed records. | `force_delete` |
| `ImpersonateAction` | Start impersonating a user from their record. | `HasImpersonation` |
| `SaveSectionAction` | Save a section from its Edit footer. | `update` |
| `add_export()`, `ExportBulkAction` | Export from the header, toolbar or selection. | `view_any` then `export` |
| `add_import()` | Start an import from a header or toolbar. | `import` or its fallback `create` |
| `CreateAction` | Create a record from a relation header. | `create` |
| `AttachAction`, `DetachAction`, `DetachBulkAction` | Change many-to-many links in a manager. | Related `update` |
| `AssociateAction`, `DissociateAction`, `DissociateBulkAction` | Set or clear a foreign key in a manager. | Related `update` |

Import the actions from `halogen::action` and `ExportBulkAction` from `halogen::export`. The relation actions also have exports in `halogen::relation_manager`. The built-in IDs are reserved.

## Adjust a built-in action

Use `add_with` to change one occurrence. This `record_actions` function returns an `Actions<OrderResource>` menu with a large **View** slide-over, the usual **Edit** action and a renamed delete command.

::include[../../../rust/examples/shop/docs/actions/src/built_in_actions.rs#actions/built-in-actions/1]{meta='title="src/admin/resources/orders.rs"'}

Only `ViewAction` takes `in_modal`. It can open a read-only sheet even when a View page exists. A regular resource's **Edit** still navigates to the editor.

## Copy a record

`ReplicateAction` starts with exposed form values. In the product row menu, omit photos and change the slug, SKU and status before validation.

::include[../../../rust/examples/shop/docs/actions/src/built_in_actions.rs#actions/built-in-actions/2]{meta='title="src/admin/resources/products.rs"'}

The copy starts as a draft. Passwords start blank and related repeater records stay with the original. A repeated suffix can still violate uniqueness. Invalid values return `422` without creating a product.

A plugin's [related value](../../extending/build-a-plugin.md#keep-a-products-reorder-point) that copies itself, such as a media collection's files, goes to the copy. To keep it with the original, name its field in `excluded_attributes` beside the columns, as `Attribute::related_value("photos")` names a media field called `photos`. The boot refuses a name that no field of the form keeps a related value under.

Replication checks `create` and runs form validation and hooks in the creation workflow. The write has its own transaction. Success emits `RecordCreated` and opens the copy for editing. Registration rejects replication options on other actions. Record-store resources use their create page and don't support replication.

## Replace a built-in action's write

| Callback | Arguments | Replacement |
|---|---|---|
| `CreateAction::create_with` | Data and user | Create from a relation header and return the record. |
| `EditAction::save_with` | Record, data and user | Save a modal edit and return `()`. |
| `DeleteAction::delete_with` | Record and user | Delete at this placement and return `()`. |

Each async callback returns `laravel::Result`. The surrounding checks, validation, hooks, transactions and events still run. A navigating edit rejects `save_with`. Override `save_record` on the resource for an Edit page.

## Soft deletes

Declare the trash column and filter and implement `restore` and `force_delete`. A soft delete can offer **Restore** in its toast. Permanent deletion asks for confirmation and reports **Deleted permanently.**

## Testing

Use `call_action::<R, A>` in [action tests](../testing/actions.md). Exercise both policy answers and read the record back after deleting or restoring it.

## See also

- How-to: [Place actions on pages](placing-actions.md)
- How-to: [Delete, trash and restore records](../resources/soft-deletes.md)
- How-to: [Manage related records](../resources/relation-managers.md)
- Explanation: [The life of a write](../concepts/writes.md)
