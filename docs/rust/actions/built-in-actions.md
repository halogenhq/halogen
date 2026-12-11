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

Built-in actions use the resource's forms, policies and write pipeline for common record operations. Register their types in the same lists as application actions.

## The actions

| Type or registration | Placement and result | Ability |
|---|---|---|
| `EditAction` | Rows and View headers; Edit page or supported edit modal | `update` |
| `ViewAction` | Rows and Edit headers; View page or read-only modal | `view`, falling back to `update` |
| `DeleteAction` | Record placements; delete and return to the list | `delete` |
| `DeleteBulkAction` | Selection bar; delete and clear selection | `delete` per record |
| `ReplicateAction` | Record placements; create a validated copy | `create` |
| `RestoreAction`, `RestoreBulkAction` | Trashed records; restore | `restore` |
| `ForceDeleteAction`, `ForceDeleteBulkAction` | Trashed records; permanently delete | `force_delete` |
| `ImpersonateAction` | User records; begin impersonation | `HasImpersonation` |
| `SaveSectionAction` | Edit section footer; save its fields | `update` |
| `add_export()`, `ExportBulkAction` | Header, toolbar or selection; export | `view_any`, then `export` |
| `add_import()` | Header or toolbar; import | `import`, falling back to `create` |
| `CreateAction` | Relation header; create related record | `create` |
| `AttachAction`, `DetachAction`, `DetachBulkAction` | Many-to-many manager; change links | Related `update` |
| `AssociateAction`, `DissociateAction`, `DissociateBulkAction` | Foreign-key manager; change owner | Related `update` |

Import actions from `halogen::action`; `ExportBulkAction` lives in `halogen::export`. Relation actions are also exported by `halogen::relation_manager`. Custom actions cannot take reserved built-in IDs.

## Adjust a built-in action

Override one placement through `add_with`:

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

`in_modal` belongs to View only. It opens a read-only modal even when the resource has a View page. Simple resources and relation managers can edit in modals; an ordinary Edit trigger navigates to its edit page.

## Copy a record

Replication starts with exposed form values. Exclude attributes and mutate typed data to give the copy its own unique keys:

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

Passwords start blank and has-many repeater records remain with the original. The create policy, form validation, hooks and dedicated transaction apply. Invalid copies return `422` without writing. A successful copy emits `RecordCreated` and opens its Edit page.

The copy options belong to `ReplicateAction`; another action rejects them during registration. Record-store resources create records through their create page and cannot replicate.

## Replace a built-in action's write

| Callback | Replaces |
|---|---|
| `CreateAction::create_with` | Relation-header creation; receives data and user |
| `EditAction::save_with` | Supported modal save; receives record, data and user |
| `DeleteAction::delete_with` | Delete at that placement; receives record and user |

These async callbacks return `laravel::Result` of the created record or `()`. Authorization, validation, version checks, hooks, transactions and events still surround them. A navigating Edit action rejects an action-specific save callback; use the resource's `save_record` for the edit page.

## Soft deletes

Declare the resource's trash column and add its trash filter before offering Restore and Force delete. Policies must implement their corresponding abilities. Soft Delete offers Restore without hard-delete confirmation. Permanent deletion asks for confirmation and reports **Deleted permanently.**

## Testing

Call a built-in by type through `call_action::<R, A>`. Include allowed and denied roles, and check stored records after deletions and restores. [Test actions](../testing/actions.md) gives the request assertions.

## See also

- How-to: [Place actions on pages](placing-actions.md)
- How-to: [Delete, trash and restore records](../resources/soft-deletes.md)
- How-to: [Manage related records](../resources/relation-managers.md)
- Explanation: [The life of a write](../concepts/writes.md)
