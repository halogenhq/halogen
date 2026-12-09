---
title: Built-in actions
description: Every action Halogen ships, from Edit and Delete to Replicate, Restore and the relation managers' Attach, with where it appears, what it does and the policy method it asks.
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

Halogen's own actions are types, as yours are. `actions.add::<DeleteAction>()` lists one, `add_with::<ViewAction>(|definition| definition.in_modal())` adjusts one, and `halogen::testing` runs them as it runs yours. No action of yours may take a built-in action's name: the boot refuses it.

## The actions

| Action | Where | Does | Asks the policy |
|---|---|---|---|
| `EditAction` | Rows, the View page's header, a relation manager's rows | Opens the record's edit page. On a [simple resource](../resources/simple-resources.md), it opens the list's edit modal, with the slide-over and width that `add_with` gives it; in a relation manager, the manager's edit modal. | `update` |
| `ViewAction` | Rows, the edit page's header, a relation manager's rows | Opens the record's View page, or with `in_modal()` shows the record read-only in a modal over the list | `view` |
| `DeleteAction` | Rows, the edit page's header, a relation manager's rows | Deletes the record once the user confirms in a modal that names it, then goes to the list, keeping the list's search, filters and page when it ran from a row. On a soft-deleting resource, puts the record in the trash without asking, and its toast offers **Restore**. | `delete` |
| `DeleteBulkAction` | The toolbar, a relation manager's toolbar | Deletes each selected record once the user confirms how many will go, and clears the selection. On a soft-deleting resource, puts them in the trash without asking, with **Restore** on the toast. | `delete`, per record |
| `ReplicateAction` | Rows, the edit and View pages' headers | Copies the record through the resource's form once the user confirms (see [Copy a record](#copy-a-record)) | `create` |
| `RestoreAction`, `RestoreBulkAction` | Rows, the edit and View pages' headers, the toolbar, of a soft-deleting resource | Takes a record in the trash out of it, or each selected one. Shows on records in the trash alone. | `restore` |
| `ForceDeleteAction`, `ForceDeleteBulkAction` | The same places | Deletes a record in the trash from the database, or each selected one, once the user confirms. Shows on records in the trash alone. | `force_delete` |
| `ImpersonateAction` | The rows and the edit and View pages' headers of a resource of the panel's users | Acts as the record's user, in a panel with [impersonation](../users-and-access/impersonation.md) | `HasImpersonation` |
| `SaveSectionAction` | A form section's `footer_actions`, on the edit page | Saves the section's fields alone, through the page's own save, and leaves the other fields' changes unsaved | `update` |
| The export, `add_export()` | The list's header or the toolbar | Opens the [export](../resources/exports.md)'s dialog, then downloads the records the list's search, filters, tab and sort select | `view_any`, then `export` |
| `ExportBulkAction` | The toolbar, among the bulk actions | Opens the export's dialog from the selection bar, and downloads the selected records | `view_any`, then `export` |
| The import, `add_import()` | The list's header or the toolbar | Opens the [import](../resources/imports.md)'s dialog, which writes records from a CSV file or an Excel workbook | `import`, or `create` |
| `CreateAction` | A relation manager's header | Creates a related record through the relation, in a modal with the manager's form | `create` |
| `AttachAction`, `DetachAction` | A `#[belongs_to_many]` relation manager's header and rows | Links existing records to the owner, and unlinks one, while the records themselves stay | The related `update` |
| `AssociateAction`, `DissociateAction` | The header and rows of a relation manager with a `foreign_key` | Sets the foreign key of existing records to the owner, and clears it on one | The related `update` |
| `DetachBulkAction`, `DissociateBulkAction` | A relation manager's toolbar | Detaches or dissociates each selected record | The related `update` |

All of them are in `halogen::action`, except `ExportBulkAction`, which is in `halogen::export`. The relation managers' own, from `CreateAction` down, are also in `halogen::relation_manager`. [Manage related records](../resources/relation-managers.md) covers the pickers of Attach and Associate.

On a resource over a [record store](../resources/record-stores.md), View, Edit and Delete read and write through the store. Such a resource has no trash, no export and no import, and a `ReplicateAction` in its rows fails its run, since a store creates its records from the create page alone.

## Adjust a built-in action

`add_with` takes the action's definition, so every [option](reference.md#actiondefinition) applies. The orders list has no View page, so its rows show an order read-only in a modal:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ViewAction};
use halogen::{Icon, Width};

use crate::admin::resources::OrderResource;

fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    actions.group(
        ActionGroup::new()
            .add_with::<ViewAction>(|definition| {
                definition
                    .in_modal()
                    .slide_over()
                    .modal_width(Width::Large)
                    .icon(Icon::Eye)
            })
            .add::<EditAction>()
            .add_with::<DeleteAction>(|definition| definition.label("Delete order")),
    )
}
# fn main() {}
```

Only `ViewAction` opens in a modal, so any other action that sets `in_modal()` panics while it is listed.

## Copy a record

`ReplicateAction` starts the copy from the record's values for the form's fields, as the edit page shows them, except for a password field, which starts blank, and a has-many repeater's records, which stay with the original. Two options shape the copy:

| Method | Does |
|---|---|
| `excluded_attributes((Product::images,))` | Leaves those columns out of the copy, for the form's defaults to fill |
| `mutate_record_data_using(\|data, record\| ..)` | Changes the values through a `FormData` of the model, with the original record to read from |

A product's variant starts as a copy of the product, without its photos, under a slug and a SKU of its own, as a draft:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ReplicateAction};

use crate::admin::resources::ProductResource;
use crate::models::{Product, ProductStatus};

fn record_actions(actions: Actions<ProductResource>) -> Actions<ProductResource> {
    actions.group(
        ActionGroup::new()
            .add::<EditAction>()
            .add_with::<ReplicateAction>(|definition| {
                definition
                    .label("Duplicate as a variant")
                    .excluded_attributes((Product::images,))
                    .mutate_record_data_using(|data, product: &Product| {
                        data.set(Product::slug, format!("{}-variant", product.slug));
                        data.set(Product::sku, format!("{}-V", product.sku));
                        data.set(Product::status, ProductStatus::Draft);
                    })
            })
            .add::<DeleteAction>(),
    )
}
# fn main() {}
```

The copy is created as the create page creates a record: under the policy's `create`, the form's validation, the resource's hooks and a transaction of its own, and it dispatches `RecordCreated` rather than `ActionRan`. An invalid copy, such as one that repeats a unique slug, answers `422` and writes nothing, so a resource with a unique column changes that column in `mutate_record_data_using`. A copy that succeeds shows the create's toast and opens the copy's edit page. Only `ReplicateAction` makes copies, so any other action that sets either option panics while it is listed.

## Replace a built-in action's write

A resource's `create_using`, `save_using` and `delete_using` replace the model's write on every page and modal of the resource (see [Replace a write](../resources/replacing-writes.md)). Three built-in actions replace it for one place alone, through `add_with`:

| Method | Replaces | Where it runs |
|---|---|---|
| `CreateAction::using(write)` | The insert of a related record | A relation manager's header, which then relates the record `write` returns to the owner |
| `EditAction::using(write)` | The update of a record | Where the action edits in a modal: a relation manager's rows and a simple resource's list. A resource whose `EditAction` opens its edit page fails to boot with it, since that page saves through `save_using`. |
| `DeleteAction::using(write)` | The delete of a record | The rows and headers that list it, between `before_delete` and `after_delete` |

`write` is an `async fn` or an async closure typed by the action's model and the panel's user: `(data, user)` for a create, `(record, data, user)` for an update and `(record, user)` for a delete, each returning a `laravel::Result` of the record or of `()`. Every step around it stays: the authorization, the version check, the validation, `mutate_before_*`, the transaction, the `after_*` hooks, the write event and the [activity log](../realtime-and-collaboration/activity-log.md).

## Soft deletes

On a resource that names its trash column in `soft_deletes`, the deletes put records in the trash, Restore and Force delete serve the trash, and a [`TrashedFilter`](../tables/trashed-filter.md) lists what's in it. The policy needs `restore` and `force_delete`, or the resource doesn't compile. Restore's toast reads "Restored." and Force delete's "Deleted permanently.". [Delete, trash and restore records](../resources/soft-deletes.md) shows the whole setup.

## Testing

`halogen::testing` runs a built-in action by its type, as `call_action::<OrderResource, DeleteAction>(&order.number, ())`, and `assert_resource_smoke` walks each resource's list, pages and writes for each role, its delete included. [Test actions](../testing/actions.md) has the samples.

## See also

- How-to: [Place actions on pages](placing-actions.md)
- How-to: [Delete, trash and restore records](../resources/soft-deletes.md)
- How-to: [Manage related records](../resources/relation-managers.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
