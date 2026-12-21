---
title: Delete, trash and restore records
description: Configure a trash, restore deleted records and authorize permanent deletion through built-in actions.
type: how-to
related:
  - tables/trashed-filter
  - actions/reference
  - actions/results
  - users-and-access/policies
prerequisites:
  - users-and-access/authorization
filament: Soft deletes
---

Let admins recover deleted customers and decide separately who can remove a row for good. Start with the [customer policy](../../users-and-access/authorization.md) and a nullable deletion time.

## Store the deletion time

Add a nullable `deleted_at` while altering the customers table, and register the migration under its name, `2026_12_10_004000_add_deleted_at_to_customers_table` in Shop.

::include[../../../go/examples/shop/database/migrations/migrations.go#resources/soft-deletes/1]{meta='title="database/migrations/migrations.go"'}

Declare `DeletedAt *time.Time` on `Customer`. Laravel Go's models have no trash of their own, so a model query of your application keeps the deleted records. Use the [resource's scoped query](../../users-and-access/authorization.md#scoping), `ScopedQuery`, where code must leave the trash out, or add the condition yourself.

## Authorize recovery and erasure

Add `Restore` and `ForceDelete` beside `Delete`. This policy lets the whole team work with customers but keeps all three operations for admins, each with its own denial.

::include[../../../go/examples/shop/policies/policies.go#resources/soft-deletes/2]{meta='title="policies/policies.go"'}

A resource with a trash needs both abilities, and one whose policy leaves either out stops the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: SoftDeletes needs both Restore and ForceDelete on its policy
```

Each ability answers as `Delete` does, with `auth.Deny` and the reason that the user reads, as [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes) describes.

## Configure the resource

Name the timestamp with `SoftDeletes`, a function that returns a pointer to the probe's field. Add a **Deleted customers** filter, group the row actions and give the toolbar the matching bulk actions.

::include[../../../go/examples/shop/docs/resources/soft-deletes/admin/customers.go#resources/soft-deletes/3]{meta='title="admin/customers.go"'}

**Delete** sets the timestamp with no confirmation, since the trash keeps the record. **Restore** clears it, and **Force delete** asks for confirmation before it removes the row and the [files that its fields stored](../forms/file-upload.md#without_deleting_files_with_record), which the trash keeps. A bulk action checks each record and skips the rows in the wrong state. A permanent deletion from a record page returns to the list.

The filter offers **Without deleted records**, **With deleted records** and **Only deleted records**. A list without the filter leaves the trash out.

## Restore from the delete's toast

A delete's toast offers **Restore** to a user whom `Restore` allows, and stays until that user closes it. Other users get the message alone. The bulk delete's **Restore** puts back the records that it deleted.

A [relation manager](relation-managers.md) deletes through its related resource. When the orders' resource keeps a trash, deleting an order from a customer's Orders tab offers the same **Restore**, which the orders' resource checks against its own policy. [Restore a deleted record](../../actions/results.md#restore-a-deleted-record) covers the offer and its expiry.

## Keep the trash out of related data

Every read that goes through the resource leaves its trash out: its scoped queries, and the options of a relationship select over its records.

A table of another resource leaves the trash out of its aggregates over this resource's records. The customers' list, for example, counts each customer's orders without the orders in the trash, when the orders' resource keeps one:

- `table.NewCountTextColumn`, `NewExistsTextColumn`, `NewSumTextColumn` and `NewAvgTextColumn`.
- A sort by a count, which orders the rows by the count that they show.

A [relationship column](../tables/relationship-columns.md) over several records, such as each customer's order numbers, leaves out those in the trash, in the list and in its export, and a [search](../tables/search.md#search-a-related-records-column) through the relationship looks outside the trash too. Over a `belongs_to` both read the record without the trash condition, so an order whose customer is in the trash still shows the customer's name and is found by it.

## Keep write history

A move to the trash and a permanent deletion dispatch `RecordDeleted`, and a restore dispatches `RecordUpdated`. The [activity log](activity-log.md) records these events. The delete hooks surround the move to the trash, and a `DeleteFunc` on the Delete action replaces it.

Record pages and action lookups still find a record in the trash within the user's and the tenant's scopes, which makes its recovery possible.

## Check configuration and retention rules

Each of these stops the boot: a nested resource with `SoftDeletes`, a `TrashedFilter` on a resource without it, and a Restore or Force delete action on a resource without it, as for the customers' Restore:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: restore needs SoftDeletes on its resource
```

Foreign keys can still prevent a permanent removal while orders reference a customer. Match `ForceDelete` to those constraints and your retention rules.

## Test the trash

Call the actions with `halogentest.CallAction`, read the toast's restore control with `ToastActionURL`, post to it, and query each state of the filter, `?filter[trashed]=0` for the trash alone. Repeat with a user whom the policy refuses recovery and permanent deletion. The [action assertions](../testing/actions.md) and [Test resource pages and writes](../testing/resources.md) set the tests up.

## See also

- Reference: [TrashedFilter](../tables/trashed-filter.md)
- How-to: [Let users undo](../../actions/results.md#undo)
- How-to: [Manage related records](relation-managers.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
