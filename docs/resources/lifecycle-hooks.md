---
title: Lifecycle Hooks
description: Change form values, stop a write or replace the way a resource creates, saves and deletes records.
type: how-to
related:
  - resources/creating-records
  - resources/editing-records
  - resources/deleting-records
  - reference/events
  - tables/reordering
---

## Introduction

A lifecycle hook lets you run code before or after Halogen changes a record. For example, your team may delete customers, but you may want to keep a customer's address until their last order ships.

Use :rust[`before_delete`]:go[`BeforeDelete`] to check for pending or processing orders. If you return an error, Halogen stops before moving the customer to the trash:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/customers.go#resources/lifecycle-hooks/1]{meta='title="admin/customers.go"'}

The [policy](../users/policies.md) decides who may delete a customer. The hook checks whether the customer's orders allow the deletion to go ahead. It runs whether a delete [moves the customer to the trash](deleting-records.md) or removes them for good.

## Changing the values a form shows

Sometimes you know a useful starting value for a field that's empty. Use :rust[`mutate_before_fill`]:go[`MutateBeforeFill`] to change the values Halogen puts in the form.

For example, if an order has shipped but the shipping time is missing, suggest the time the customer placed it:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/4]{meta='title="src/admin/resources/orders.rs" preview="Order 10263 with the time it was placed filled in under Shipped at."'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/filled/orders.go#resources/lifecycle-hooks/4]{meta='title="admin/orders.go"'}

The user may correct the suggestion before saving. Filling the form leaves the stored record and its version alone.

## Changing validated values [#change-the-forms-values-before-theyre-written]

If you want to change what Halogen writes, use :rust[`mutate_before_create`]:go[`MutateBeforeCreate`] when creating a record or :rust[`mutate_before_save`]:go[`MutateBeforeSave`] when editing one. Both run after validation.

Suppose someone marks an order as shipped but leaves the shipping time blank. You may fill in the current time for them. Read the status with :rust[`FormData::get`]:go[`FormData.Get`] and set the time with :rust[`insert`]:go[`Set`]:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/orders.go#resources/lifecycle-hooks/3]{meta='title="admin/orders.go"'}

:::rust
For a nullable column, `Some(None)` means the value is empty. `None` means the form holds no value for that field. The example leaves a missing field alone.
:::

:::go
Use the fields of `data.Record()` with `Get` and `Set`. The second value from `Get` tells you whether the form holds a value for the field. If it does, a `nil` shipping time means it was left empty.
:::

### Reading extra input

Suppose the form asks whether to send an order confirmation. You need the answer after creating the order, but you don't need a database column for it.

:::rust
Declare the [extra input](../forms/fields.md) with `input`. The create and save hooks receive it alongside the user. Without extra input, they receive `&()`:
:::

:::go
Use `FormWithExtra` to declare [extra input](../forms/fields.md). Read it inside a hook using `form.Extra` with the request context:
:::

::include[../../rust/examples/shop/docs/forms/src/field_basics/extra_inputs.rs#forms/field-basics/extra-inputs-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/extra-inputs/admin/orders.go#forms/field-basics/extra-inputs-1]{meta='title="admin/orders.go"'}

If you only need to supply a value when creating the record, use :rust[`Hidden::fill_on_create`]:go[`FillOnCreateFunc`] on a [hidden field](../forms/hidden.md). Here Halogen records the ID of the user entering the order:

::include[../../rust/examples/shop/docs/forms/src/field_basics/hidden.rs#forms/field-basics/hidden-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/hidden/admin/orders.go#forms/field-basics/hidden-1]{meta='title="admin/orders.go"'}

## Running checks before a write

Suppose the store publishes its category menu in the background. While the menu is publishing, you want the team to wait before renaming a category or changing the order of the menu.

You may share the check across several hooks:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/publishing]{meta='title="src/admin/resources/menu.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/menu.go#resources/lifecycle-hooks/publishing]{meta='title="admin/menu.go"'}

Use :rust[`before_create`]:go[`BeforeCreate`] before an insert and :rust[`before_save`]:go[`BeforeSave`] before an update. :rust[`before_save`]:go[`BeforeSave`] receives the stored record before Halogen applies the changes.

For a [reorderable table](../tables/reordering.md), :rust[`before_reorder`]:go[`BeforeReorder`] receives the categories in the requested order, before Halogen writes their positions:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/check]{meta='title="src/admin/resources/menu.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/menu.go#resources/lifecycle-hooks/check]{meta='title="admin/menu.go"'}

## Working with the saved record

Use :rust[`after_create`]:go[`AfterCreate`] and :rust[`after_save`]:go[`AfterSave`] when you need the saved record. After a reorder, :rust[`after_reorder`]:go[`AfterReorder`] receives the categories with their saved positions.

An after hook may run before the transaction commits. If you send mail, dispatch a job or call another service, use :rust[`db::after_commit`]:go[`db.AfterCommit`] to wait until the change is certain. For example, you may clear the cached menu:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/forget]{meta='title="src/admin/resources/menu.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/menu.go#resources/lifecycle-hooks/forget]{meta='title="admin/menu.go"'}

Call the same function from each hook so the store reloads the menu on the next visit:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/refresh]{meta='title="src/admin/resources/menu.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/menu.go#resources/lifecycle-hooks/refresh]{meta='title="admin/menu.go"'}

### After deletion

The :rust[`after_delete`]:go[`AfterDelete`] hook receives the deleted record:rust[ as it was before the deletion]. For example, you may clear the cached catalog when an admin removes a product:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/products.go#resources/lifecycle-hooks/2]{meta='title="admin/products.go"'}

## Rolling back a failed write

When the user submits a form, Halogen runs these checks and hooks in order:

1. Halogen checks permission. For an update, it also checks the [form lock](editing-records.md#locking-the-form) and any [submitted version](#stale-saves).
2. It validates the fields and calls the hook that changes the validated values.
3. It runs the before hook, writes the record and saves its related values. A record that this one belongs to is saved first.
4. It runs the after hook. An edit that changes the record dispatches [`RecordUpdated`](../reference/events.md).

An error stops the operation. If the write runs in a transaction, even an error in an after hook can roll it back. Outside a transaction, an error can't undo a write that already succeeded.

By default, Halogen opens transactions for operations that need them, such as a versioned update. To wrap creates, saves and deletes across your panel, use :rust[`database_transactions`]:go[`DatabaseTransactions`]:

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/writes/panel.go#panels/configuration/2]{meta='title="admin/panel.go"'}

You may opt a resource out using :rust[`database_transactions = false`]:go[`WithoutDatabaseTransactions`]. :rust[If the panel doesn't use them, `database_transactions = true` turns them on for one resource. ]Operations that require their own transaction still use one:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/transactions]{meta='title="src/admin/resources/tags.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/tags.go#resources/lifecycle-hooks/transactions]{meta='title="admin/tags.go"'}

## Replacing a write [#replacing-writes]

If changing a few values isn't enough, you may perform the database operation yourself. Halogen still checks permission, validates form input, runs the surrounding hooks and records the change.

### Creating a record

Use :rust[`create_record`]:go[`CreateRecordFunc`] to supply values the form doesn't ask for. Return the record you created so Halogen can open its page.

For example, the store may assign the next order number on the server:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/replacing-writes-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/replacing-writes/admin/orders.go#resources/lifecycle-hooks/replacing-writes-1]{meta='title="admin/orders.go"'}

:::warning
Two people placing orders at the same time can read the same last number. If your store accepts concurrent orders, allocate numbers with a database sequence or a locked counter and enforce uniqueness in the database.
:::

### Updating a record

Use :rust[`save_record`]:go[`SaveRecordFunc`] to replace the update. Here the tag form edits only the name. When it changes, the store also updates the slug:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/save]{meta='title="src/admin/resources/tags.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/tags.go#resources/lifecycle-hooks/save]{meta='title="admin/tags.go"'}

:::rust
The method takes the stored record and validated `FormData`. Return the saved record.
:::

:::go
Your function receives the stored record and the changes as `db.Values`. Return an error if the update fails.
:::

### Deleting a record

Use :rust[`delete_record`]:go[`DeleteRecordFunc`] if your orders must keep pointing to the customer row. For example, the store may replace the customer's name and email address and clear their phone number:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/replacing-writes-2]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/replacing-writes/admin/customers.go#resources/lifecycle-hooks/replacing-writes-2]{meta='title="admin/customers.go"'}

This replaces the deletion itself. Even on a resource with soft deletes, the customer stays out of the trash unless your code sets the deletion time.

### Changing one action

You may change how a [relation manager](managing-relationships.md) creates a tag using :rust[`CreateAction::create_with`]:go[`CreateFunc`]. Use :rust[`EditAction::save_with`]:go[`SaveFunc`] to change how its Edit modal saves.

Here the manager creates a slug when adding a tag to a product. Renaming the tag from the product keeps its slug:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/manager]{meta='title="src/admin/resources/tags.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/tags.go#resources/lifecycle-hooks/manager]{meta='title="admin/tags.go"'}

The Edit override also works on a [simple resource](listing-records.md#simple-resources). If Edit opens a separate page, use :rust[`save_record`]:go[`SaveRecordFunc`] on the resource instead.

To change just one Delete action, use :rust[`DeleteAction::delete_with`]:go[`DeleteFunc`]. Here the row action clears the customer's contact details. Other Delete actions keep their usual behaviour:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/replacing-writes-3]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/replacing-writes/erase/customers.go#resources/lifecycle-hooks/replacing-writes-3]{meta='title="admin/customers.go"'}

## Checking for concurrent edits [#stale-saves]

If two people edit the same record, Halogen compares the submitted version before it runs the save hooks. See [handling conflicting edits](editing-records.md#stale-saves) to use a save counter, check an action's version and test what happens to the second save.

## Available methods

Choose the hook for the operation and the values you need.

| Option | Rust | Go | Does |
|---|---|---|---|
| Fill | `mutate_before_fill` | `MutateBeforeFill` | Change the starting values without saving them. |
| Validated input | `mutate_before_create`, `mutate_before_save` | `MutateBeforeCreate`, `MutateBeforeSave` | Change the values before a write. |
| Values | `FormData::get`, `insert` | `Record`, `Get`, `Set` | Read and change submitted fields. |
| Extra input | `input` | `FormWithExtra`, `form.Extra` | Read form values outside the model. |
| Hidden value | `Hidden::fill_on_create` | `FillOnCreateFunc` | Supply a value on creation. |
| Create | `before_create`, `after_create` | `BeforeCreate`, `AfterCreate` | Check creation or use the created record. |
| Save | `before_save`, `after_save` | `BeforeSave`, `AfterSave` | Work with the stored or saved record. |
| Delete | `before_delete`, `after_delete` | `BeforeDelete`, `AfterDelete` | Run before or after deletion. |
| Order | `before_reorder`, `after_reorder` | `BeforeReorder`, `AfterReorder` | Check the requested order or read saved positions. |
| Transactions | `database_transactions` | `DatabaseTransactions`, `WithoutDatabaseTransactions` | Set the panel default or opt out. |
| Commit | `db::after_commit` | `db.AfterCommit` | Wait for a successful commit. |
| Resource | `create_record`, `save_record`, `delete_record` | `CreateRecordFunc`, `SaveRecordFunc`, `DeleteRecordFunc` | Replace a model operation. |
| One action | `create_with`, `save_with`, `delete_with` | `CreateFunc`, `SaveFunc`, `DeleteFunc` | Replace a manager's creation, a modal save or one deletion. |
