---
title: Add inputs the record doesn't store
description: Collect validated input for resource hooks without writing that input to a model column.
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

An order form can ask whether to email the customer without a column on `Order` for the answer. Declare the answer beside the resource and read it in a [lifecycle hook](../../resources/lifecycle-hooks.md).

## Add an input to a resource's form

Derive `halogen::Input`, `Serialize` and `Deserialize` on `OrderInput`, and set `input = OrderInput` on `OrderResource`. Its `Form<Order>` then takes `OrderInput::send_confirmation` beside `Order::number` and the customer select.

::include[../../../rust/examples/shop/docs/forms/src/extra_inputs.rs#forms/extra-inputs/1]{meta='title="src/admin/resources/orders.rs"'}

The toggle starts on and shows on Create alone. The resource imports `mail` and `Message` from `laravel::mail`, and its `after_create` queues the message when the user leaves the toggle on and the customer is found.

## Receive the input in the hooks

`input = OrderInput` sets the `Input` type of the resource's `ResourceHooks`, so every create and save hook takes `input: &OrderInput` right before the user. Here `after_create` takes the saved `&Order` first and returns `laravel::Result<()>`.

The create hooks are `mutate_before_create(data, input, user)`, `before_create(input, user)` and `after_create(record, input, user)`, and the save hooks take the input after the record. A hook that names another type fails to compile, and a resource without `input` takes `&()`.

## Leave an input out of some saves

Edit submits without the toggle. `#[serde(default)]` decodes the missing member as `false`, and the field's `default(true)` sets what the user sees on Create.

Allow for missing members wherever an expression or an access check leaves them out too. A required member that is missing fails the decode with a `400`.

## Confirm a value typed twice

Set `TextInput::confirmed` on the value you store, and give the extra member the same name followed by `_confirmation`. In `CustomerResource`, the two inputs bind to `Customer::email` and `CustomerInput::email_confirmation`.

::include[../../../rust/examples/shop/docs/forms/src/extra_inputs.rs#forms/extra-inputs/2]{meta='title="src/admin/resources/customers.rs"'}

A mismatch puts the error on `email` and stops the write. For a password, name the second member `password_confirmation` and take password entry for both fields.

## Show a value on the edit page

The record holds no value for an extra input on Edit. Supply one in `mutate_before_fill(data, record, user)`, which runs before the form fills and formats its fields. View leaves the input out. On submit, a mutation hook changes what the other hooks receive.

## Inputs of actions and schema pages

An [action](../actions/modals.md) names its struct as `type Input` and receives it in `handle`. A [schema page](../../panels/pages.md#schema-pages) fills its data in `mount` and receives it in `submit`. [Repeater](repeater.md) items derive `halogen::Input` too, and their data lives in the parent's JSON list.

## What the record never stores

Extra members stay out of the write events' changes and the import's columns. A hook that runs during an import receives the members' serde defaults. Browser drafts remember ordinary extra inputs, and password fields stay out of drafts.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
