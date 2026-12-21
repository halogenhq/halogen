---
title: Action reference
description: Name an action, choose a built-in operation and customize the write or the values copied from a record.
type: reference
related:
  - actions
  - actions/placing-actions
  - actions/modals
  - actions/results
  - resources/replacing-writes
prerequisites:
  - actions
filament: Actions
api:
  rust: halogen::action::ActionDefinition
  go: halogenhq.dev/halogen/action.Definition
---

Give an action an explicit ID to keep its URL when you rename its type.

::include[../../rust/examples/shop/docs/actions/src/reference.rs#actions/reference/1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/actions/reference/admin/ship_order.go#actions/reference/1]{meta='title="admin/ship_order.go"'}

## Action IDs

By default, `MarkAsShipped` becomes `mark-as-shipped`. :rust[The derive sets `ActionName::NAME`. An invalid `#[action(id = "...")]` fails compilation.]:go[Set `Name` on the definition. The panel checks the ID at boot.] Use lowercase ASCII kebab case. List an ID only once per placement, including inside groups.

### Targets and handlers [#the-traits]

Choose the [target](index.md), then configure the [trigger](placing-actions.md#triggers), [modal](modals.md) and [result](results.md). See :rust[the [action module](https://docs.rs/halogen/latest/halogen/action/)]:go[the [action package](https://pkg.go.dev/halogenhq.dev/halogen/action)] for signatures.

## Built-in actions

Use :rust[`halogen::action`]:go[the `action` package] unless qualified below. The resource's policy checks the ability at that placement.

| Option | Rust | Go | Does |
|---|---|---|---|
| Edit | `EditAction` | `NewEditAction` | Opens the editor with update access. |
| View | `ViewAction` | `NewViewAction` | Checks view, falling back to update. |
| Delete | `DeleteAction`, `DeleteBulkAction` | `NewDeleteAction`, `NewDeleteBulkAction` | Checks delete per record. |
| Copy | `ReplicateAction` | `NewReplicateAction` | Checks create. |
| Restore | `RestoreAction`, `RestoreBulkAction` | `NewRestoreAction`, `NewRestoreBulkAction` | Checks restore on trashed records. |
| Permanent deletion | `ForceDeleteAction`, `ForceDeleteBulkAction` | `NewForceDeleteAction`, `NewForceDeleteBulkAction` | Requires force delete and confirmation. |
| Impersonation | `ImpersonateAction` | `accounts.NewImpersonateAction` | Checks `HasImpersonation` on a user. |
| Section | `SaveSectionAction` | `NewSaveSectionAction` | Saves Edit section fields with update access. |
| Export | `add_export`, `halogen::export::ExportBulkAction` | `NewExportAction`, `NewExportBulkAction` | Checks list and export access. |
| Import | `add_import` | `NewImportAction` | Checks import, falling back to create. |
| Create | `CreateAction` | `NewCreateAction` | Creates from a relation header with create access. |
| Many-to-many | `AttachAction`, `DetachAction`, `DetachBulkAction` | `NewAttachAction`, `NewDetachAction`, `NewDetachBulkAction` | Checks update on related records. |
| Foreign key | `AssociateAction`, `DissociateAction`, `DissociateBulkAction` | `NewAssociateAction`, `NewDissociateAction`, `NewDissociateBulkAction` | Checks update before changing the owner. |

For [soft deletes](../rust/resources/soft-deletes.md), set :rust[`soft_deletes`]:go[`SoftDeletes`] and add the trash filter. In a [relation manager](../rust/resources/relation-managers.md), put creation in the header and changes to existing links on rows or the selection.

Use :rust[`add_with` and `in_modal`]:go[`InModal` on the View action] to open a read-only dialog. Add :rust[`slide_over`]:go[`SlideOver`] to open it from the side.

::include[../../rust/examples/shop/docs/actions/src/reference.rs#actions/reference/built-in-actions-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/actions/reference/builtinactions/orders.go#actions/reference/built-in-actions-1]{meta='title="admin/orders.go"'}

### Copy a record

Omit photos with :rust[`excluded_attributes`]:go[`ExcludedAttributes`]. Change unique values with :rust[`mutate_record_data_with`]:go[`MutateRecordDataFunc`] before create validation. A duplicate slug returns `422` without writing.

::include[../../rust/examples/shop/docs/actions/src/reference.rs#actions/reference/built-in-actions-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/actions/reference/builtinactions/products.go#actions/reference/built-in-actions-2]{meta='title="admin/products.go"'}

A successful copy goes through the create hooks and emits `RecordCreated`. Passwords start blank. Related repeater records stay with the original. To exclude a plugin value that copies itself, pass :rust[`Attribute::related_value` with the field name]:go[the field pointer] alongside the columns.

### Replace a write

| Option | Rust | Go | Does |
|---|---|---|---|
| Creation | `CreateAction::create_with` | `CreateFunc` | Replaces creation from a relation header. |
| Modal save | `EditAction::save_with` | `SaveFunc` | Saves a simple resource or manager edit. |
| Deletion | `DeleteAction::delete_with` | `DeleteFunc` | Replaces deletion here. |

Checks, hooks and events still run. For an Edit page, set :rust[`save_record`]:go[`SaveRecordFunc`] on the [resource](../rust/resources/replacing-writes.md).
