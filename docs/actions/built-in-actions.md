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

Halogen supplies typed actions for record operations, related records, imports and exports; register them through the same lists as application actions.

## The actions

| Action | Placement | Behavior | Authorization |
|---|---|---|---|
| `EditAction` | Rows, View header, relation rows | Opens Edit; simple resources and relation managers use an edit modal | `update` |
| `ViewAction` | Rows, edit header, relation rows | Opens View; `in_modal()` shows a read-only modal | `view`, falling back to `update` when absent |
| `DeleteAction` | Rows, edit header, relation rows | Confirms hard deletion and returns to the list; soft deletion offers Restore without confirmation | `delete` |
| `DeleteBulkAction` | Selection bars | Deletes selected records and clears selection; soft deletion offers Restore | `delete` for each record |
| `ReplicateAction` | Rows, edit and View headers | Creates a validated copy after confirmation | `create` |
| `RestoreAction`, `RestoreBulkAction` | Soft-delete record placements and selection bars | Restores trashed records | `restore` |
| `ForceDeleteAction`, `ForceDeleteBulkAction` | Soft-delete record placements and selection bars | Confirms permanent deletion of trashed records | `force_delete` |
| `ImpersonateAction` | Rows and record headers of a user resource | Starts [impersonation](../users-and-access/impersonation.md) | `HasImpersonation` |
| `SaveSectionAction` | Edit form section footer | Saves that section while leaving other edits unsaved | `update` |
| `add_export()` | List header or toolbar | Opens the [export dialog](../resources/exports.md) for list matches | `view_any`, then `export` |
| `ExportBulkAction` | Selection bar | Exports selected records | `view_any`, then `export` |
| `add_import()` | List header or toolbar | Opens the [import dialog](../resources/imports.md) for CSV or Excel | `import`, falling back to `create` |
| `CreateAction` | Relation header | Creates a record through the relation using its form | `create` |
| `AttachAction`, `DetachAction` | Many-to-many relation header and rows | Links or unlinks existing records without deleting them | Related `update` |
| `AssociateAction`, `DissociateAction` | Foreign-key relation header and rows | Sets or clears an existing record's owner key | Related `update` |
| `DetachBulkAction`, `DissociateBulkAction` | Relation selection bar | Unlinks selected records | Related `update` |

Import actions from `halogen::action`, except `ExportBulkAction` from `halogen::export`. Relation actions are also available in `halogen::relation_manager`. [Manage related records](../resources/relation-managers.md) describes their pickers and owner checks.

Custom actions cannot use reserved built-in names. On a [record-store resource](../resources/record-stores.md), View, Edit and Delete use the store. Stores have no trash, export or import. Replicate fails because store records are created through the create page.

## Adjust a built-in action

Use `add_with` to customize the [definition](reference.md#actiondefinition) for one placement. This orders menu opens View in a slide-over:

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

Shop's orders also have a View page. `in_modal()` chooses the read-only modal for this trigger; it is accepted only on `ViewAction` and panics during registration on other actions. On [simple resources](../resources/simple-resources.md), Edit uses the configured modal width and slide-over options.

## Copy a record

[Copy a record](#copy-a-record) with `ReplicateAction`, starting from values exposed by the edit form. Password fields start blank, and has-many repeater records stay with the original. Configure the copy with:

| Method | Effect |
|---|---|
| `excluded_attributes((Product::images,))` | Omit columns so form defaults can fill them |
| `mutate_record_data_with(\|data, product: &Product\| ..)` | Change typed `FormData` using the original record |

Give a product variant its own slug and SKU and leave out its images:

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
                    .mutate_record_data_with(|data, product: &Product| {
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

The create policy, form validation, resource hooks and a dedicated transaction apply. A successful copy dispatches `RecordCreated`, shows the create toast and opens the copy's edit page. An invalid copy returns `422` and writes nothing; give unique columns distinct values in the mutation.

These copy options belong only to `ReplicateAction`. Setting them on another action panics during registration.

## Replace a built-in action's write

Use resource-level `create_record`, `save_record` or `delete_record` to [replace writes throughout the resource](../resources/replacing-writes.md). To replace a write only where an action is registered, pass its `using` callback to `add_with`:

| Method | Replacement | Callback arguments |
|---|---|---|
| `CreateAction::create_with(write)` | Relation header insert; returned record is related to the owner | Data and user |
| `EditAction::save_with(write)` | Simple-resource or relation-manager modal update | Record, data and user |
| `DeleteAction::delete_with(write)` | Delete in the registered row or header placement | Record and user |

Callbacks are async functions or closures returning `laravel::Result` of the created record or `()`. Authorization, version checks, validation, mutation hooks, transactions, after hooks, events and [activity logging](../realtime-and-collaboration/activity-log.md) surround the replacement as usual. The delete callback runs between `before_delete` and `after_delete`.

An Edit action that navigates to the edit page cannot use an action-specific replacement; this fails at boot. Set the resource's `save_record` for that page.

## Soft deletes

Configure `soft_deletes` with the trash column and add a [`TrashedFilter`](../tables/trashed-filter.md). Delete then moves live records to trash; Restore and Force delete appear only on trashed records. The policy must implement `restore` and `force_delete` or the resource fails to compile.

Restore reports “Restored.”; Force delete reports “Deleted permanently.”. [Delete, trash and restore records](../resources/soft-deletes.md) covers setup and recovery.

## Testing

Call built-ins by type, such as `call_action::<OrderResource, DeleteAction>(&order.number, ())`. `assert_resource_smoke` also checks resource writes, including deletion, for each role. [Test actions](../testing/actions.md) covers endpoint assertions.

## See also

- How-to: [Place actions on pages](placing-actions.md)
- How-to: [Delete, trash and restore records](../resources/soft-deletes.md)
- How-to: [Manage related records](../resources/relation-managers.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
