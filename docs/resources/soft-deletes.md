---
title: Soft deletes
description: Keep deleted records in the trash, filter the list and authorize recovery separately from permanent deletion.
type: how-to
related:
  - resources/pages
  - resources/lifecycle-hooks
  - resources/activity-log
  - actions/undo
  - tables/filter-basics
filament: TrashedFilter
---

Soft deletes keep the record and its files until someone permanently deletes it.

::include[../../rust/examples/shop/docs/resources-data/src/soft_deletes.rs#resources/soft-deletes/3]{meta='title="src/admin/resources/customers.rs" preview="A Customers list with a Filters button and each customer’s name over their email."'}

::include[../../go/examples/shop/docs/resources/soft-deletes/admin/customers.go#resources/soft-deletes/3]{meta='title="admin/customers.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Deletion time | `soft_deletes` | `SoftDeletes` | Set a nullable timestamp on deletion. |
| Trash | `DeleteAction`, `DeleteBulkAction` | `NewDeleteAction`, `NewDeleteBulkAction` | Move one record or a selection to the trash. |
| Recovery | `RestoreAction`, `RestoreBulkAction` | `NewRestoreAction`, `NewRestoreBulkAction` | Clear the timestamp. |
| Erasure | `ForceDeleteAction`, `ForceDeleteBulkAction` | `NewForceDeleteAction`, `NewForceDeleteBulkAction` | Permanently remove deleted records. |
| List | `TrashedFilter::new` | `NewTrashedFilter` | Offer active records, deleted records or both. |

## Store the deletion time

Add the column to the customers table and expose it as :rust[`deleted_at`]:go[`DeletedAt`] on the model.

::include[../../rust/examples/shop/docs/resources-data/src/soft_deletes.rs#resources/soft-deletes/1]{meta='title="database/migrations/2026_12_10_004000_add_deleted_at_to_customers_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#resources/soft-deletes/1]{meta='title="database/migrations/migrations.go"'}

Give the policy separate :rust[`delete`]:go[`Delete`], :rust[`restore`]:go[`Restore`] and :rust[`force_delete`]:go[`ForceDelete`] abilities. Both recovery and permanent deletion need policy methods even if you hide the actions.

::include[../../rust/examples/shop/docs/resources-data/src/soft_deletes.rs#resources/soft-deletes/2]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/policies/policies.go#resources/soft-deletes/2]{meta='title="policies/policies.go"'}

The deletion toast offers [**Restore**](../rust/actions/undo.md#restore-a-deleted-record) when the user can recover the record. Deletion dispatches `RecordDeleted`. Recovery dispatches `RecordUpdated`. A [replacement delete](lifecycle-hooks.md#replacing-writes) takes over the write.

## TrashedFilter [#trashed-filter]

Add the filter to a soft-deleting resource. It reads the resource's deletion column. Boot rejects a filter on a resource without one.

::include[../../rust/examples/shop/docs/resources-data/src/soft_deletes.rs#resources/soft-deletes/trashed-filter-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/soft-deletes/trashed-filter/admin/products.go#resources/soft-deletes/trashed-filter-1]{meta='title="admin/products.go"'}

Use the [shared filter options](../rust/tables/filter-basics.md) for :rust[`name`]:go[`Name`], :rust[`label`]:go[`Label`] and :rust[`always_visible`]:go[`AlwaysVisible`]. The filter starts outside the trash and has no configurable default.

| Value of `filter[trashed]` | Records |
|---|---|
| Missing or unrecognized | Active only |
| `1` or `true` | Active and deleted |
| `0` or `false` | Deleted only |

On the product policy, reserve both recovery and permanent deletion for admins.

::include[../../rust/examples/shop/docs/resources-data/src/soft_deletes.rs#resources/soft-deletes/trashed-filter-3]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/policies/policies.go#resources/soft-deletes/trashed-filter-3]{meta='title="policies/policies.go"'}

## Keep the trash out of related data

Use the [scoped query](../users-and-access/authorization.md) in application code. Relationship choices, manager rows and related counts exclude deleted records. A relationship column listing several values omits deleted records too. A belongs-to column can still show the name of a deleted customer on an order.

| Option | Rust | Go | Does |
|---|---|---|---|
| Count | `TextColumn::count` | `NewCountTextColumn` | Count active related records. |
| Existence | `TextColumn::exists`, `IconColumn::exists` | `NewExistsTextColumn`, `NewExistsIconColumn` | Show whether any active records remain. |
| Total | `TextColumn::sum` | `NewSumTextColumn` | Add values across active records. |
| Average | `TextColumn::avg` | `NewAvgTextColumn` | Average values across active records. |

A [nested resource](relation-managers.md#nested-resources) can't use soft deletes. A [record store](record-stores.md) handles deletion itself.
