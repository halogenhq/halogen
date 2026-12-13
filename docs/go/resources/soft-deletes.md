---
title: Delete, trash and restore records
description: Configure a trash, restore deleted records and authorize permanent deletion through built-in actions.
type: how-to
related:
  - tables/trashed-filter
  - actions/built-in-actions
  - actions/undo
  - users-and-access/policies
prerequisites:
  - concepts/authorization
filament: Soft deletes
---

Keep deleted records in a trash that the team recovers from, and reserve permanent deletion for an explicit ability.

Read [Policies and record scopes](../concepts/authorization.md) and define the resource's policy before you show the recovery controls.

## Store the deletion time

Add a nullable deletion timestamp, and register the migration under its name, `2026_12_10_004000_add_deleted_at_to_customers_table` in Shop:

::include[../../../go/examples/shop/database/migrations/migrations.go#resources/soft-deletes/1]{meta='title="database/migrations/migrations.go"'}

The model's field is `DeletedAt *time.Time`. Laravel for Go's models have no trash of their own, so your application's own model queries don't leave deleted records out; add the condition yourself outside the resource's queries.

## Authorize recovery and erasure

A resource with a trash requires both policy abilities:

::include[../../../go/examples/shop/policies/policies.go#resources/soft-deletes/2]{meta='title="policies/policies.go"'}

A resource whose policy leaves either out stops the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: SoftDeletes needs both Restore and ForceDelete on its policy
```

Each ability returns the same denials as the others, `auth.Deny` with the reason the user reads.

## Configure the resource

Name the timestamp with `SoftDeletes`, a function that returns a pointer to the probe's field, and add the filter and the actions:

::include[../../../go/examples/shop/docs/resources/soft-deletes/admin/customers.go#resources/soft-deletes/3]{meta='title="admin/customers.go"'}

**Delete** sets the timestamp, with no confirmation, since the trash keeps the record. **Restore** clears it, and **Force delete** confirms a permanent removal. A bulk action checks each record and skips the records whose trash state it doesn't apply to.

The trash filter offers **Without deleted records**, **With deleted records** and **Only deleted records**, and a list without it leaves the trash out. A permanent deletion from a record page returns to the list.

## Restore from the delete's toast

A delete's toast offers **Restore** for a user whom `Restore` allows, and stays until that user closes it. A user whom `Restore` refuses gets the toast without it. The bulk delete's Restore puts back the records that it deleted.

A relation manager deletes through its related resource, so deleting a customer's order from the customer's Orders tab puts the order in the trash when the orders' resource keeps one. Its toast offers the same Restore, which that resource checks against its own policy. [Let users undo](../actions/undo.md) covers the offer and its expiry.

## Keep the trash out of related data

Every read that goes through the resource leaves its trash out: its scoped queries, as `ScopedQuery` returns them, and the options of a relationship select over its records.

A table of another resource leaves the trash out of its aggregates over this resource's records. The customers' list, for example, counts each customer's orders without the orders in the trash, when the orders' resource keeps one:

- `table.NewCountTextColumn`, `NewExistsTextColumn`, `NewSumTextColumn` and `NewAvgTextColumn`.
- A sort by a count, which orders the rows by the count they show.

A [relationship column](../tables/relationship-columns.md) reads its related record without the trash condition: an order whose customer is in the trash still shows the customer's name, since the order points at it.

## Keep write history

A move to the trash and a permanent deletion dispatch `RecordDeleted`; a restore dispatches `RecordUpdated`. The delete hooks surround the move to the trash, and a `DeleteFunc` on the Delete action replaces it. Record pages and action lookups still find a record in the trash inside the user's and the tenant's boundaries, which makes its recovery possible.

## Check configuration and retention rules

Each of these stops the boot: a nested resource with `SoftDeletes`, a `TrashedFilter` on a resource without it, and a Restore or Force delete action on a resource without it, as for the customers' Restore:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: restore needs SoftDeletes on its resource
```

Foreign keys still constrain a permanent deletion. Shop can't erase a customer that an order references unless its database schema allows it. Align `ForceDelete` with your retention rules and relationships rather than treating it as an unconditional delete.

## Test the trash

Call the actions with `halogentest.CallAction`, read the toast's restore control with `ToastActionURL`, post to it, and then query each state of the trash filter, `?filter[trashed]=0` for the trash alone. Also test a user whom the policy refuses recovery and permanent deletion. [Test resource pages and writes](../testing/resources.md) sets the tests up.

## See also

- Reference: [TrashedFilter](../tables/trashed-filter.md)
- How-to: [Let users undo](../actions/undo.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
