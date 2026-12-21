---
title: Add inputs the record doesn't store
description: Collect validated input for a resource's hooks in a struct beside the model, without writing it to any column.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
filament: Virtual fields and dehydrated(false)
---

An order form can ask whether to email the customer without a column on `Order` for the answer. Declare the answer in a struct beside the resource and read it in a [lifecycle hook](../../resources/lifecycle-hooks.md).

## Add an input to a resource's form

Give `OrderInput` a `bool` with its JSON name in snake case, and set the orders' form with `FormWithExtra` in place of `Form`. Its function receives a probe of `OrderInput` beside the order's, and the fields point into either: `&o.Number` and the customer select beside `&in.SendConfirmation`.

::include[../../../go/examples/shop/docs/forms/extra-inputs/admin/orders.go#forms/extra-inputs/1]{meta='title="admin/orders.go"'}

The toggle starts on and shows on Create alone. `AfterCreate` reads it with `form.Extra[OrderInput](ctx)`, and queues the message when the user leaves it on and the customer is found.

The form validates the extra fields as its others and writes none of them. A [relation manager](https://pkg.go.dev/halogenhq.dev/halogen#RelationManager.FormWithExtra) takes `FormWithExtra` too.

**Checked at boot:** the input is a struct, and none of its fields has a column's JSON name, `Unique`, an upload or collaboration, since only a column of the record holds those. An `OrderInput` field tagged `json:"number"` stops `laravel.New`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its form: the extra input's number field has the name of a column of models.Order: give the field another name, and write the column from the field of models.Order
```

## Receive the input in the hooks

`form.Extra[OrderInput](ctx)` returns a pointer to what the user entered, in each hook of the write and of the fill: `MutateBeforeCreate`, `BeforeCreate`, `CreateRecordFunc` and `AfterCreate` on a create, `MutateBeforeSave`, `BeforeSave`, `SaveRecordFunc` and `AfterSave` on a save, and `MutateBeforeFill`. A mutation hook changes what the later hooks receive through that pointer.

`form.Extra` panics outside those hooks, and for another type than the form's input, as `auth.User` does for another user type. The type argument names the struct, so a hook reads the fields it needs without an assertion.

## Leave an input out of some saves

Edit submits without the toggle. On a create, a field that the request leaves out holds its `Default`. A field that a save leaves out, or that an expression or an ability hides, holds its Go zero value, so `SendConfirmation` is `false` in a save hook.

Write the hooks for the zero value wherever a visibility rule leaves the field out.

## Confirm a value typed twice

Set `Confirmed` on the input of the value you store, and give the extra input a field whose JSON name is the column's followed by `_confirmation`. In `Customers`, the two inputs bind to `&c.Email` and `&in.EmailConfirmation`.

::include[../../../go/examples/shop/docs/forms/extra-inputs/admin/customers.go#forms/extra-inputs/2]{meta='title="admin/customers.go"'}

A mismatch puts the error on `email` and stops the write. For a password, tag the second field `json:"password_confirmation"` and give both inputs `Password`. A password input may sit over a column that the record's JSON leaves out with `json:"-"`, as a hash is.

## Show a value on the edit page

The record holds no value for an extra field on Edit, so the edit page shows it empty. Supply one in `MutateBeforeFill`, which runs before the form fills and formats its fields: take `in := form.Extra[OrderInput](ctx)` and call `data.Set(&in.SendConfirmation, true)`. Only a field that the hook sets has a value on the page.

The View page leaves the extra fields out. On submit, a mutation hook changes what the other hooks receive.

## Inputs of actions and schema pages

An [action's modal](../actions/modals.md) binds an input struct of its own, the second type argument of its `action.Definition`, and its `Handle` receives the decoded value. A [schema page](../../panels/pages.md#schema-pages) edits a struct `D` that `MountFunc` fills and `SubmitFunc` receives. A [repeater](repeater.md)'s item is a struct too, and its data lives in the column's JSON list.

## What the record never stores

Extra fields stay out of the write events' changes and the import's columns. An import's rows and `Replicate` show no form, so a hook that runs there receives the fields' zero values, and a `Required` extra field doesn't stop them. Browser drafts remember ordinary extra fields, and password fields stay out of drafts.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- How-to: [Run code around writes](../../resources/lifecycle-hooks.md)
