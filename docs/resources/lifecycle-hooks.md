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

Use :rust[`before_delete`]:go[`BeforeDelete`]:php[`beforeDelete`] to check for pending or processing orders. :rust[If you return an error, Halogen stops before moving the customer to the trash:]:go[If you return an error, Halogen stops before moving the customer to the trash:]:php[If you throw an exception, Halogen stops before it deletes the customer:]

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/customers.go#resources/lifecycle-hooks/1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Hooks/CustomerResource.php#resources/lifecycle-hooks/1]{meta='title="app/Admin/CustomerResource.php"'}

The [policy](../users/policies.md) decides who may delete a customer. The hook checks whether the customer's orders allow the deletion to go ahead.:rust[ It runs whether a delete [moves the customer to the trash](deleting-records.md) or removes them for good.]:go[ It runs whether a delete [moves the customer to the trash](deleting-records.md) or removes them for good.]:php[ It runs whether a delete [moves the customer to the trash](deleting-records.md) or removes them for good. A `409` keeps the user on the page and shows them your message.]

## Changing the values a form shows

Sometimes you know a useful starting value for a field that's empty. Use :rust[`mutate_before_fill`]:go[`MutateBeforeFill`]:php[`mutateBeforeFill`] to change the values Halogen puts in the form.

For example, if an order has shipped but the shipping time is missing, suggest the time the customer placed it:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/4]{meta='title="src/admin/resources/orders.rs" preview="Order 10263 with the time it was placed filled in under Shipped at."'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/filled/orders.go#resources/lifecycle-hooks/4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Hooks/Fill/OrderResource.php#resources/lifecycle-hooks/4]{meta='title="app/Admin/OrderResource.php"'}

The user may correct the suggestion before saving. Filling the form leaves the stored record and its version alone.

## Changing validated values [#change-the-forms-values-before-theyre-written]

If you want to change what Halogen writes, use :rust[`mutate_before_create`]:go[`MutateBeforeCreate`]:php[`mutateBeforeCreate`] when creating a record or :rust[`mutate_before_save`]:go[`MutateBeforeSave`]:php[`mutateBeforeSave`] when editing one. Both run after validation.

Suppose someone marks an order as shipped but leaves the shipping time blank. You may fill in the current time for them. :rust[Read the status with `FormData::get` and set the time with `insert`:]:go[Read the status with `FormData.Get` and set the time with `Set`:]:php[Your method receives the values by column, and returns those to write:]

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/orders.go#resources/lifecycle-hooks/3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Hooks/OrderResource.php#resources/lifecycle-hooks/3]{meta='title="app/Admin/OrderResource.php"'}

:::rust
For a nullable column, `Some(None)` means the value is empty. `None` means the form holds no value for that field. The example leaves a missing field alone.
:::

:::go
Use the fields of `data.Record()` with `Get` and `Set`. The second value from `Get` tells you whether the form holds a value for the field. If it does, a `nil` shipping time means it was left empty.
:::

:::php
An empty value is `null`. If the form holds no value for a field, the array has no key for it. The example leaves a missing field alone.
:::

### Reading extra input

Suppose the form asks whether to send an order confirmation. You need the answer after creating the order, but you don't need a database column for it.

:::rust
Declare the [extra input](../forms/fields.md) with `input`. The create and save hooks receive it alongside the user. Without extra input, they receive `&()`:
:::

:::go
Use `FormWithExtra` to declare [extra input](../forms/fields.md). Read it inside a hook using `form.Extra` with the request context:
:::

:::php
Declare the [extra input](../forms/fields.md) with the `input` method of the columns. Halogen doesn't write it to the record. Once the record is saved, `onInputs` receives it by name. It runs after `afterCreate` and `afterSave`, so ask the order whether it was created just then:
:::

::include[../../rust/examples/shop/docs/forms/src/field_basics/extra_inputs.rs#forms/field-basics/extra-inputs-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/extra-inputs/admin/orders.go#forms/field-basics/extra-inputs-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Hooks/Extra/OrderResource.php#forms/field-basics/extra-inputs-1]{meta='title="app/Admin/OrderResource.php"'}

:rust[If you only need to supply a value when creating the record, use `Hidden::fill_on_create` on a [hidden field](../forms/hidden.md). Here Halogen records the ID of the user entering the order:]:go[If you only need to supply a value when creating the record, use `FillOnCreateFunc` on a [hidden field](../forms/hidden.md). Here Halogen records the ID of the user entering the order:]:php[If you only need to supply a value when creating the record, add it in `mutateBeforeCreate`. Here Halogen records the ID of the user entering the order:]

::include[../../rust/examples/shop/docs/forms/src/field_basics/hidden.rs#forms/field-basics/hidden-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/hidden/admin/orders.go#forms/field-basics/hidden-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/app/Admin/OrderResource.php#forms/field-basics/hidden-1]{meta='title="app/Admin/OrderResource.php"'}

## Running checks before a write

Suppose the store publishes its category menu in the background. While the menu is publishing, you want the team to wait before renaming a category or changing the order of the menu.

You may share the check across several hooks:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/publishing]{meta='title="src/admin/resources/menu.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/menu.go#resources/lifecycle-hooks/publishing]{meta='title="admin/menu.go"'}

::include[../../php/examples/shop/docs/app/Hooks/CategoryResource.php#resources/lifecycle-hooks/publishing]{meta='title="app/Admin/CategoryResource.php"'}

Use :rust[`before_create`]:go[`BeforeCreate`]:php[`beforeCreate`] before an insert and :rust[`before_save`]:go[`BeforeSave`]:php[`beforeSave`] before an update. :rust[`before_save`]:go[`BeforeSave`]:php[`beforeSave`] :rust[receives the stored record before Halogen applies the changes.]:go[receives the stored record before Halogen applies the changes.]:php[receives the record with its changes, before Halogen saves them. Its `getOriginal` method returns the stored values.]

:rust[For a [reorderable table](../tables/reordering.md), `before_reorder` receives the categories in the requested order, before Halogen writes their positions:]:go[For a [reorderable table](../tables/reordering.md), `BeforeReorder` receives the categories in the requested order, before Halogen writes their positions:]:php[Here both of them wait for the menu:]

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/check]{meta='title="src/admin/resources/menu.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/menu.go#resources/lifecycle-hooks/check]{meta='title="admin/menu.go"'}

::include[../../php/examples/shop/docs/app/Hooks/CategoryResource.php#resources/lifecycle-hooks/check]{meta='title="app/Admin/CategoryResource.php"'}

## Working with the saved record

Use :rust[`after_create`]:go[`AfterCreate`]:php[`afterCreate`] and :rust[`after_save`]:go[`AfterSave`]:php[`afterSave`] when you need the saved record.:rust[ After a reorder, `after_reorder` receives the categories with their saved positions.]:go[ After a reorder, `AfterReorder` receives the categories with their saved positions.]

:rust[An after hook may run before the transaction commits.]:go[An after hook may run before the transaction commits.]:php[An after hook runs before the transaction commits.] If you send mail, dispatch a job or call another service, use :rust[`db::after_commit`]:go[`db.AfterCommit`]:php[`DB::afterCommit`] to wait until the change is certain. For example, you may clear the cached menu:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/forget]{meta='title="src/admin/resources/menu.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/menu.go#resources/lifecycle-hooks/forget]{meta='title="admin/menu.go"'}

::include[../../php/examples/shop/docs/app/Hooks/CategoryResource.php#resources/lifecycle-hooks/forget]{meta='title="app/Admin/CategoryResource.php"'}

Call the same function from each hook so the store reloads the menu on the next visit:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/refresh]{meta='title="src/admin/resources/menu.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/menu.go#resources/lifecycle-hooks/refresh]{meta='title="admin/menu.go"'}

::include[../../php/examples/shop/docs/app/Hooks/CategoryResource.php#resources/lifecycle-hooks/refresh]{meta='title="app/Admin/CategoryResource.php"'}

### After deletion

The :rust[`after_delete`]:go[`AfterDelete`]:php[`afterDelete`] hook receives the deleted record:rust[ as it was before the deletion]. For example, you may clear the cached catalog when an admin removes a product:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/products.go#resources/lifecycle-hooks/2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Hooks/ProductResource.php#resources/lifecycle-hooks/2]{meta='title="app/Admin/ProductResource.php"'}

## Rolling back a failed write

When the user submits a form, Halogen runs these checks and hooks in order:

:::rust
1. Halogen checks permission. For an update, it also checks the [form lock](editing-records.md#locking-the-form) and any [submitted version](#stale-saves).
2. It validates the fields and calls the hook that changes the validated values.
3. It runs the before hook, writes the record and saves its related values. A record that this one belongs to is saved first.
4. It runs the after hook. An edit that changes the record dispatches [`RecordUpdated`](../reference/events.md).
:::

:::go
1. Halogen checks permission. For an update, it also checks the [form lock](editing-records.md#locking-the-form) and any [submitted version](#stale-saves).
2. It validates the fields and calls the hook that changes the validated values.
3. It runs the before hook, writes the record and saves its related values. A record that this one belongs to is saved first.
4. It runs the after hook. An edit that changes the record dispatches [`RecordUpdated`](../reference/events.md).
:::

:::php
1. Halogen checks permission.
2. It validates the fields. For an update, it then checks the [submitted version](#stale-saves).
3. It calls the hook that changes the validated values.
4. It runs the before hook, writes the record and saves its related values.
5. It runs the after hook, then `onInputs` if the form has extra input.

After the transaction, Halogen dispatches `RecordCreated`, `RecordUpdated` or `RecordDeleted`, which you find in `Halogen\Events`. An edit that changes nothing dispatches no event.
:::

:::rust
An error stops the operation. If the write runs in a transaction, even an error in an after hook can roll it back. Outside a transaction, an error can't undo a write that already succeeded.
:::

:::go
An error stops the operation. If the write runs in a transaction, even an error in an after hook can roll it back. Outside a transaction, an error can't undo a write that already succeeded.
:::

:::php
An exception stops the operation. The hooks and the write share a transaction, so even an exception in an after hook rolls the write back.
:::

:::rust
By default, Halogen opens transactions for operations that need them, such as a versioned update. To wrap creates, saves and deletes across your panel, use `database_transactions`:

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/2]{meta='title="src/admin/mod.rs"'}
:::

:::go
By default, Halogen opens transactions for operations that need them, such as a versioned update. To wrap creates, saves and deletes across your panel, use `DatabaseTransactions`:

::include[../../go/examples/shop/docs/panels/configuration/writes/panel.go#panels/configuration/2]{meta='title="admin/panel.go"'}
:::

:::rust
You may opt a resource out using `database_transactions = false`. If the panel doesn't use them, `database_transactions = true` turns them on for one resource. Operations that require their own transaction still use one:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/transactions]{meta='title="src/admin/resources/tags.rs"'}
:::

:::go
You may opt a resource out using `WithoutDatabaseTransactions`. Operations that require their own transaction still use one:

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/tags.go#resources/lifecycle-hooks/transactions]{meta='title="admin/tags.go"'}
:::

## Replacing a write [#replacing-writes]

If changing a few values isn't enough, you may perform the database operation yourself. Halogen still checks permission, validates form input, runs the surrounding hooks and records the change.

### Creating a record

Use :rust[`create_record`]:go[`CreateRecordFunc`]:php[`createRecord`] to supply values the form doesn't ask for. :php[It receives the order with the form's values, before it's saved. ]Return the record you created so Halogen can open its page.

For example, the store may assign the next order number on the server:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/replacing-writes-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/replacing-writes/admin/orders.go#resources/lifecycle-hooks/replacing-writes-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Hooks/Numbered/OrderResource.php#resources/lifecycle-hooks/replacing-writes-1]{meta='title="app/Admin/OrderResource.php"'}

:::warning
Two people placing orders at the same time can read the same last number. If your store accepts concurrent orders, allocate numbers with a database sequence or a locked counter and enforce uniqueness in the database.
:::

### Updating a record

Use :rust[`save_record`]:go[`SaveRecordFunc`]:php[`saveRecord`] to replace the update. Here the tag form edits only the name. When it changes, the store also updates the slug:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/save]{meta='title="src/admin/resources/tags.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/tags.go#resources/lifecycle-hooks/save]{meta='title="admin/tags.go"'}

::include[../../php/examples/shop/docs/app/Hooks/TagResource.php#resources/lifecycle-hooks/save]{meta='title="app/Admin/TagResource.php"'}

:::rust
The method takes the stored record and validated `FormData`. Return the saved record.
:::

:::go
Your function receives the stored record and the changes as `db.Values`. Return an error if the update fails.
:::

:::php
The method receives the tag with the form's values, before they're saved. Save the tag, or throw an exception if you can't.
:::

### Deleting a record

Use :rust[`delete_record`]:go[`DeleteRecordFunc`]:php[`deleteRecord`] if your orders must keep pointing to the customer row. For example, the store may replace the customer's name and email address and clear their phone number:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/replacing-writes-2]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/replacing-writes/admin/customers.go#resources/lifecycle-hooks/replacing-writes-2]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Hooks/Erased/CustomerResource.php#resources/lifecycle-hooks/replacing-writes-2]{meta='title="app/Admin/CustomerResource.php"'}

:php[Return `false` to refuse the deletion. ]This replaces the deletion itself. Even on a resource with soft deletes, the customer stays out of the trash unless your code sets the deletion time.

### Changing one action

You may change how a [relation manager](managing-relationships.md) creates a tag using :rust[`CreateAction::create_with`]:go[`CreateFunc`]:php[`CreateAction::createUsing`]. Use :rust[`EditAction::save_with`]:go[`SaveFunc`]:php[`EditAction::saveUsing`] to change how its Edit modal saves.

Here the manager creates a slug when adding a tag to a product. Renaming the tag from the product keeps its slug:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/manager]{meta='title="src/admin/resources/tags.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/admin/tags.go#resources/lifecycle-hooks/manager]{meta='title="admin/tags.go"'}

::include[../../php/examples/shop/docs/app/Hooks/ProductTags.php#resources/lifecycle-hooks/manager]{meta='title="app/Admin/RelationManagers/ProductTags.php"'}

The Edit override also works on a [simple resource](listing-records.md#simple-resources). If Edit opens a separate page, use :rust[`save_record`]:go[`SaveRecordFunc`]:php[`saveRecord`] on the resource instead.

To change what the Delete button of a record does, use :rust[`DeleteAction::delete_with`]:go[`DeleteFunc`]:php[`DeleteAction::deleteUsing`]. A record may have this button on its row and in the header of its pages. Here both clear the customer's contact details. Deleting a selection removes the customers as usual:

::include[../../rust/examples/shop/docs/resources-data/src/lifecycle_hooks.rs#resources/lifecycle-hooks/replacing-writes-3]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/lifecycle-hooks/replacing-writes/erase/customers.go#resources/lifecycle-hooks/replacing-writes-3]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Hooks/OneAction/CustomerResource.php#resources/lifecycle-hooks/replacing-writes-3]{meta='title="app/Admin/CustomerResource.php"'}

All of these buttons send the same request, so Halogen can't tell them apart. If they don't delete in the same way, the panel :rust[doesn't start]:go[doesn't start]:php[doesn't start while `APP_DEBUG` is on, and its test fails]. Remember the Edit page: its header has a Delete button until you declare :rust[`edit_header_actions`]:go[`EditHeaderActions`]:php[`editHeaderActions`].

:::rust
Give each button the same function. Halogen can't compare two function pointers or two closures that capture values, so it refuses them. If no button should delete the usual way, use `delete_record` on the resource.
:::

:::go
Give each button the same function. A closure or a method such as `r.erase` is a different value each time you write it, so keep it in a variable and pass that to each button. If no button should delete the usual way, use `DeleteRecordFunc` on the resource.
:::

:::php
Give each button the same method, as in `$this->erase(...)`. Two closures that you write out are never the same, even with the same code. If no button should delete the usual way, use `deleteRecord` on the resource.
:::

## Checking for concurrent edits [#stale-saves]

If two people edit the same record, Halogen compares the submitted version before it runs the save hooks. See [handling conflicting edits](editing-records.md#stale-saves) :rust[to use a save counter, check an action's version and test what happens to the second save.]:go[to use a save counter, check an action's version and test what happens to the second save.]:php[to see what happens to the second save.]

## Available methods

Choose the hook for the operation and the values you need.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Fill | `mutate_before_fill` | `MutateBeforeFill` | `mutateBeforeFill` | Change the starting values without saving them. |
| Validated input | `mutate_before_create`, `mutate_before_save` | `MutateBeforeCreate`, `MutateBeforeSave` | `mutateBeforeCreate`, `mutateBeforeSave` | Change the values before a write. |
| Values | `FormData::get`, `insert` | `Record`, `Get`, `Set` | | Read and change submitted fields. |
| Extra input | `input` | `FormWithExtra`, `form.Extra` | `input`, `onInputs` | Read form values outside the model. |
| Hidden value | `Hidden::fill_on_create` | `FillOnCreateFunc` | | Supply a value on creation. |
| Create | `before_create`, `after_create` | `BeforeCreate`, `AfterCreate` | `beforeCreate`, `afterCreate` | Check creation or use the created record. |
| Save | `before_save`, `after_save` | `BeforeSave`, `AfterSave` | `beforeSave`, `afterSave` | Work with the stored or saved record. |
| Delete | `before_delete`, `after_delete` | `BeforeDelete`, `AfterDelete` | `beforeDelete`, `afterDelete` | Run before or after deletion. |
| Order | `before_reorder`, `after_reorder` | `BeforeReorder`, `AfterReorder` | | Check the requested order or read saved positions. |
| Transactions | `database_transactions` | `DatabaseTransactions`, `WithoutDatabaseTransactions` | | Set the panel default or opt out. |
| Commit | `db::after_commit` | `db.AfterCommit` | `DB::afterCommit` | Wait for a successful commit. |
| Resource | `create_record`, `save_record`, `delete_record` | `CreateRecordFunc`, `SaveRecordFunc`, `DeleteRecordFunc` | `createRecord`, `saveRecord`, `deleteRecord` | Replace a model operation. |
| One action | `create_with`, `save_with`, `delete_with` | `CreateFunc`, `SaveFunc`, `DeleteFunc` | `createUsing`, `saveUsing`, `deleteUsing` | Replace a manager's creation, a modal save or what the Delete buttons do. |
