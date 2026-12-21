---
title: Run code around a write
description: Refuse a write, change validated form values and run follow-up work in a resource's hooks.
type: how-to
related:
  - concepts/writes
  - resources/replacing-writes
  - forms/expressions
  - resources/definition
prerequisites:
  - concepts/writes
filament: Lifecycle hooks
---

A [policy](../../users-and-access/authorization.md) decides who may write. During [the resource write](../concepts/writes.md), the resource's hooks check the record, supply trusted values and run follow-up work. Each hook is a setter of `*halogen.Resource` that takes a function, so a misspelt name or a wrong signature fails to compile.

## Refuse a validated write

In the customers' `BeforeDelete`, count the customer's pending and processing orders. If any remain, return a `409` from `web.Errorf` with the count, and tell the user how to proceed.

::include[../../../go/examples/shop/docs/resources/lifecycle-hooks/admin/customers.go#resources/lifecycle-hooks/1]{meta='title="admin/customers.go"'}

The refusal stops the delete and shows its message in a danger toast. A bulk delete skips that customer and goes on with the others. A client error during a form's submission keeps the page and its input.

| Hook | Arguments after the context |
|---|---|
| `BeforeCreate` | None |
| `BeforeSave` | The record as it is stored |
| `BeforeDelete` | The record to delete |

## Run follow-up work

`AfterCreate` and `AfterSave` receive the saved record. `AfterDelete` receives the record as it was. The storefront keeps its catalog in the cache, so this product resource forgets the cached catalog once the delete commits.

::include[../../../go/examples/shop/docs/resources/lifecycle-hooks/admin/products.go#resources/lifecycle-hooks/2]{meta='title="admin/products.go"'}

A rollback undoes the database's changes alone. `db.AfterCommit` holds any other work until the delete commits, and drops it when the delete rolls back. Files need no hook: those that a [file field](../../forms/file-upload.md#keep-or-remove-stored-files) stored go with their record.

## Change validated values [#change-the-forms-values-before-theyre-written]

`MutateBeforeCreate` and `MutateBeforeSave` pass the same `*form.FormData[models.Order]` to `stampShipment`. The save's hook also receives the stored order.

::include[../../../go/examples/shop/docs/resources/lifecycle-hooks/admin/orders.go#resources/lifecycle-hooks/3]{meta='title="admin/orders.go"'}

`data.Get` takes a pointer to a field of `data.Record()`, and returns its value and whether the form has it: whether the request sent it or a hook set it. The helper sets a shipment time only for a shipped order whose request sent an empty time.

`data.Set` changes a value that the write takes. Validation has already run, so supply trusted values. Only the columns of the form's fields reach the record, and the panel supplies the tenant's key. A pointer to anything but a field of the record or of the [extra input](../../forms/field-basics.md#extra-inputs) fails the write.

## Change initial form values [#change-what-the-form-shows]

`MutateBeforeFill` receives a copy of the order as `data` and the stored order. For a shipped or delivered order with no shipment time, it shows the placement time in the picker.

::include[../../../go/examples/shop/docs/resources/lifecycle-hooks/filled/orders.go#resources/lifecycle-hooks/4]{meta='title="admin/orders.go"'}

Filling the form writes nothing, and the version that a save compares stays the stored record's. The value shows wherever the form fills from the record: the edit page, a simple resource's edit modal, a select's edit option form, and View when it shows the form. An editor can change it before saving.

## Keep operation order explicit

1. Halogen authorizes the create or the save, and checks the form's lock and the record's version.
2. It validates the input, stores the uploads, fills what `FillOnCreateFunc` sets on a create and calls the mutation hook.
3. It runs the before hook, then writes the record and its relationships.
4. It runs the after hook and dispatches the record's event. Only a change dispatches `RecordUpdated`.

A delete runs `BeforeDelete`, removes or trashes the record, calls `AfterDelete` and dispatches `RecordDeleted`. Pages, simple modals, built-in actions and import rows share the hooks.

## Errors and transactions

Every hook takes the request's `ctx context.Context` first and returns an `error`, which stops the write at its stage. Inside the write's transaction, an after hook's error rolls the database changes back too. A resource leaves the panel's [`DatabaseTransactions`](../../panels/configuration.md) with `WithoutDatabaseTransactions`. A version check, a form lock, a belongs-to-many link and a file field run in a transaction either way.

Use [event listeners](../reference/events.md) for shared work. A listener that `laravel.ListenAtDispatch` registers joins the write's transaction. The others wait for the commit.

## Read extra input

The create and save hooks read a resource's extra input with `form.Extra[OrderInput](ctx)`, once `FormWithExtra` declares it. [Add inputs the record doesn't store](../../forms/field-basics.md#extra-inputs) covers the struct, its defaults and what the fill shows.

Import rows give the extra fields their zero values. Scope the queries that you run in a hook to the tenant yourself, with [`tenancy.Key`](../../users-and-access/tenancy.md#read-the-selected-store).

## Troubleshooting

A misspelt hook isn't a method of `*halogen.Resource`, so the build fails and names the method that the type lacks. A hook of another signature fails against the setter's parameter, which the error shows: `AfterSave` takes `func(ctx context.Context, record *models.Order) error`.

A custom action runs no resource hook. A direct `model.Update` skips the resource's save hooks.

## See also

- Reference: [Events](../reference/events.md)
- How-to: [Replace a resource's writes](replacing-writes.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
