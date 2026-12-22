---
title: Deleting Records
description: Move records to the trash, find deleted records and decide who may restore or permanently delete them.
type: how-to
related:
  - resources/listing-records
  - resources/lifecycle-hooks
  - tables/filters
  - actions/results-and-undo
filament: TrashedFilter
---

## Introduction

By default, deleting a record removes it from the database. If your team sometimes deletes the wrong customer, you may keep the record and its files in the trash.

Use :rust[`soft_deletes`]:go[`SoftDeletes`] to tell Halogen which column holds the deletion time. Add :rust[`TrashedFilter::new`]:go[`NewTrashedFilter`] to the table so your team can find those customers again:

::include[../../rust/examples/shop/docs/resources-data/src/soft_deletes.rs#resources/soft-deletes/3]{meta='title="src/admin/resources/customers.rs" preview="The Customers list with Filters open and a Deleted customers filter above two customer names and email addresses."'}

::include[../../go/examples/shop/docs/resources/soft-deletes/admin/customers.go#resources/soft-deletes/3]{meta='title="admin/customers.go"'}

Deleting a customer sets the timestamp and removes the customer from the usual list. Restoring the customer clears the timestamp.

## Storing the deletion time

Add a nullable timestamp to the customers table in a migration:

::include[../../rust/examples/shop/docs/resources-data/src/soft_deletes.rs#resources/soft-deletes/1]{meta='title="database/migrations/2026_12_10_004000_add_deleted_at_to_customers_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#resources/soft-deletes/1]{meta='title="database/migrations/migrations.go"'}

Expose the column on the model as :rust[`deleted_at: Option<Timestamp>`]:go[`DeletedAt *time.Time`]. The resource uses that column for both deletion and filtering.

## Deciding who can delete and restore records

The :rust[`delete`]:go[`Delete`] ability decides who may move a customer to the trash. You may let someone recover a customer with :rust[`restore`]:go[`Restore`] and reserve :rust[`force_delete`]:go[`ForceDelete`] for people who may remove the record permanently:

::include[../../rust/examples/shop/docs/resources-data/src/soft_deletes.rs#resources/soft-deletes/2]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/policies/policies.go#resources/soft-deletes/2]{meta='title="policies/policies.go"'}

A resource with soft deletes needs both recovery and permanent deletion abilities, even if you leave the buttons out. In this example, only an admin may perform any of the three operations.

## Offering actions on the list

You may choose the actions for a single customer using :rust[`record_actions`]:go[`RecordActions`] and for a selection using :rust[`toolbar_actions`]:go[`ToolbarActions`]. The first example offers three pairs of actions.

- :rust[`DeleteAction`]:go[`NewDeleteAction`] moves a customer to the trash. :rust[`DeleteBulkAction`]:go[`NewDeleteBulkAction`] does the same for the selected customers.
- :rust[`RestoreAction`]:go[`NewRestoreAction`] brings back a deleted customer. :rust[`RestoreBulkAction`]:go[`NewRestoreBulkAction`] brings back a selection.
- :rust[`ForceDeleteAction`]:go[`NewForceDeleteAction`] and :rust[`ForceDeleteBulkAction`]:go[`NewForceDeleteBulkAction`] permanently remove records that are already in the trash.

:::warning
Permanent deletion also removes the record's files, unless another record uses them. Use Delete if your team may need to recover them.
:::

To keep an upload after its record is gone, use :rust[`without_deleting_files_with_record`]:go[`WithoutDeletingFilesWithRecord`] on the [file field](../forms/file-upload.md#keep-or-remove-stored-files). If the disk fails to delete a file, Halogen dispatches [`FilesNotDeleted`](../reference/events.md).

If the user may restore the customer, the [deletion notification](../actions/results-and-undo.md) offers **Restore**. Deleting a record dispatches `RecordDeleted`. Restoring it dispatches `RecordUpdated`. You may [listen for these events](../reference/events.md) in your application.

A [replacement delete](lifecycle-hooks.md#replacing-writes) takes over the write, including the decision to set the timestamp.

## When other records still use one

Your database may refuse a delete. Suppose each order belongs to a customer, and the foreign key doesn't say what to do with the orders when the customer goes. The database then keeps the customer, because their orders would point to nobody.

Your team sees the message "Still in use by other records, so it can't be deleted." and nothing changes. In a selection, the other records are deleted, and the message names the ones that stayed. An AI app gets the same reason with the error `refused`, and a script gets it with the status `409`.

You choose this behavior in the migration. Leave the foreign key without a rule, or restrict it, to protect a record that others need. To let the delete go through, add :rust[`cascade_on_delete`]:go[`CascadeOnDelete`] to delete the other records too, or :rust[`null_on_delete`]:go[`NullOnDelete`] to empty their column.

If you would rather explain what to do first, check it in a [`before_delete` hook](lifecycle-hooks.md) or in your policy. A soft delete never meets this rule, since the row stays in the table. A permanent delete does.

## Finding deleted records [#trashed-filter]

The trash filter reads the column you chose on the resource. If you add it to a resource without soft deletes, the panel refuses to boot.

Use :rust[`name`]:go[`Name`] to change the query string key and :rust[`label`]:go[`Label`] to change the label. To put the [filters](../tables/filters.md) above the table, use :rust[`filters_layout`]:go[`FiltersLayout`]. Use :rust[`always_visible`]:go[`AlwaysVisible`] to keep **Deleted products** in sight even when the user hasn't chosen a filter:

::include[../../rust/examples/shop/docs/resources-data/src/soft_deletes.rs#resources/soft-deletes/trashed-filter-1]{meta='title="src/admin/resources/products.rs" preview="A Products list with the Deleted products filter open and set to Without deleted records."'}

::include[../../go/examples/shop/docs/resources/soft-deletes/trashed-filter/admin/products.go#resources/soft-deletes/trashed-filter-1]{meta='title="admin/products.go"'}

On a narrow screen, the filters open from the **Filters** button. The list always starts with active records. You can't change that default. When linking to the list, use `filter[trashed]` for the customer example or `filter[deleted]` for products:

| Value | Records shown |
|---|---|
| Missing or unrecognized | Active records |
| `1` or `true` | Active and deleted records |
| `0` or `false` | Deleted records only |

On the product policy, you may reserve recovery and permanent deletion for admins:

::include[../../rust/examples/shop/docs/resources-data/src/soft_deletes.rs#resources/soft-deletes/trashed-filter-3]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/policies/policies.go#resources/soft-deletes/trashed-filter-3]{meta='title="policies/policies.go"'}

## Keeping deleted records out of related data

A deleted customer may still appear by name in an order's belongs-to column. Your team can see who placed the order without being able to choose that customer for another order.

Relationship choices, relation managers and [columns listing several related records](../tables/relationship-columns.md) leave out deleted records.

Use :rust[`TextColumn::count`]:go[`NewCountTextColumn`] to count active records. To check whether any remain, use :rust[`TextColumn::exists`]:go[`NewExistsTextColumn`] or :rust[`IconColumn::exists`]:go[`NewExistsIconColumn`]. The :rust[`TextColumn::sum`]:go[`NewSumTextColumn`] and :rust[`TextColumn::avg`]:go[`NewAvgTextColumn`] columns calculate totals and averages over those records. Use the [scoped query](../users/authorization.md) to get the same result in your own code.

A [nested resource](managing-relationships.md) can't use soft deletes. A [record store](custom-data-sources.md) decides how to delete its own records.

## Available methods

These methods control which records your team can delete, find and restore.

| Option | Rust | Go | Does |
|---|---|---|---|
| Timestamp | `soft_deletes` | `SoftDeletes` | Keep the record and set its deletion time. |
| Permissions | `delete`, `restore`, `force_delete` | `Delete`, `Restore`, `ForceDelete` | Authorize each operation separately. |
| Placement | `record_actions`, `toolbar_actions` | `RecordActions`, `ToolbarActions` | Offer actions for one row or a selection. |
| Trash | `DeleteAction`, `DeleteBulkAction` | `NewDeleteAction`, `NewDeleteBulkAction` | Move active records to the trash. |
| Recovery | `RestoreAction`, `RestoreBulkAction` | `NewRestoreAction`, `NewRestoreBulkAction` | Clear the deletion time. |
| Permanent deletion | `ForceDeleteAction`, `ForceDeleteBulkAction` | `NewForceDeleteAction`, `NewForceDeleteBulkAction` | Remove deleted records and their files. |
| Files | `without_deleting_files_with_record` | `WithoutDeletingFilesWithRecord` | Keep an upload after permanent deletion. |
| Filter | `TrashedFilter::new` | `NewTrashedFilter` | Show active records, deleted records or both. |
| Filter display | `name`, `label`, `filters_layout`, `always_visible` | `Name`, `Label`, `FiltersLayout`, `AlwaysVisible` | Set the key, label and placement. |
| Related records | `TextColumn::count`, `TextColumn::exists`, `IconColumn::exists` | `NewCountTextColumn`, `NewExistsTextColumn`, `NewExistsIconColumn` | Count active records or check for one. |
| Related values | `TextColumn::sum`, `TextColumn::avg` | `NewSumTextColumn`, `NewAvgTextColumn` | Total or average active records' values. |
