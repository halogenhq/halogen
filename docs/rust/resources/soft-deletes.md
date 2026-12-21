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

Let admins recover deleted customers and decide separately who can remove a row permanently. Start with the [customer policy](../../users-and-access/authorization.md) and a nullable deletion time.

## Store the deletion time

Call `soft_deletes()` while altering the customers table.

::include[../../../rust/examples/shop/docs/resources-data/src/soft_deletes.rs#resources/soft-deletes/1]{meta='title="database/migrations/2026_12_10_004000_add_deleted_at_to_customers_table.rs"'}

Declare `deleted_at: Option<Timestamp>` on `Customer`. Use the [resource's scoped query](../../users-and-access/authorization.md#scoping) in application code that must exclude trash. A raw model query needs its own condition.

## Authorize recovery and erasure

Add `restore` and `force_delete` alongside `delete`. This policy lets staff work with customers but reserves all three operations for admins. The shared helper returns a different denial message for each.

::include[../../../rust/examples/shop/docs/resources-data/src/soft_deletes.rs#resources/soft-deletes/2]{meta='title="src/models/customer.rs"'}

Both extra methods are required at compile time. They accept the same [authorization results](../../users-and-access/authorization.md#policies-and-scopes) as `delete`.

## Configure the resource

Set `soft_deletes = Customer::deleted_at`. Add a **Deleted customers** filter, group the row actions and give the toolbar matching bulk actions.

::include[../../../rust/examples/shop/docs/resources-data/src/soft_deletes.rs#resources/soft-deletes/3]{meta='title="src/admin/resources/customers.rs" preview="A Customers list with a Filters button and each customer’s name over their email."'}

**Delete** sets the timestamp. **Restore** clears it. **Force delete** asks for confirmation before removing the row and the [files that its fields stored](../forms/file-upload.md#without_deleting_files_with_record), which the trash keeps. Bulk actions check each record and skip rows in the wrong state. Permanent deletion from a record page returns to List.

The filter offers **Without deleted records**, **With deleted records** and **Only deleted records**. Omit the filter to keep trash off the list.

## Restore from the delete's toast

Users with recovery access get **Restore** in the deletion toast. It stays open until dismissed. Other users get the message alone. Bulk restore from the toast recovers the rows that operation deleted in one transaction.

A [relation manager](relation-managers.md) follows the related resource. If orders use soft deletes, deleting from a customer's Orders tab offers recovery through the orders resource and its policy. See [restore a deleted record](../../actions/results.md#restore-a-deleted-record) for expiry.

## Keep the trash out of related data

Scoped queries, relationship choices, manager rows and related View entries exclude trashed records. So do `TextColumn::count`, `exists`, `sum`, `avg` and `IconColumn::exists`. Sorting by count uses the same total users see.

A [relationship column](../tables/relationship-columns.md) over several records, such as each customer's order numbers, leaves out those in the trash, in the list and in its export, and a [search](../tables/search.md#search-a-related-records-column) through the relation looks outside the trash too. Over a `#[belongs_to]` relation, an order whose customer is in the trash still shows the customer's name and is found by it.

## Keep write history

Moving to trash and deleting permanently dispatch `RecordDeleted`. Restoring dispatches `RecordUpdated`. The [activity log](activity-log.md) records these events. Delete hooks surround the trash move. A replacement delete takes its place.

Record pages and action lookups can still find trashed rows for recovery within the resource and tenant scopes.

## Check configuration and retention rules

A manager inherits its related resource's trash settings. Nested resources reject soft deletes. A record store handles deletion itself. Boot rejects a trash filter without a deletion column.

Foreign keys can prevent permanent removal while orders reference a customer. Match `force_delete` to those constraints and your retention rules.

## Test the trash

Use [action assertions](../testing/actions.md) to check deletion, the toast control and recovery. Query each filter state. Repeat with a user who can't restore or permanently delete.

## See also

- Reference: [TrashedFilter](../tables/trashed-filter.md)
- How-to: [Let users undo](../../actions/results.md#undo)
- How-to: [Manage related records](relation-managers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
