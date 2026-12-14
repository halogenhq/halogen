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

An order form can ask whether to email the customer without adding a column to `Order`. Declare the answer alongside the resource and pass it to a [lifecycle hook](../resources/lifecycle-hooks.md).

## Add an input to a resource's form

Derive `halogen::Input`, `Serialize` and `Deserialize` on `OrderInput`. Set `input = OrderInput` on `OrderResource`. Its `Form<Order>` can then use `OrderInput::send_confirmation` beside `Order::number` and the customer select.

::include[../../../rust/examples/shop/src/docs/forms/extra_inputs.rs#forms/extra-inputs/1]{meta='title="src/admin/resources/orders.rs"'}

The toggle starts on and appears only on Create. The resource imports `mail` and `Message` from `laravel::mail`. Its `after_create` queues a message when the user leaves the toggle on and the customer lookup succeeds.

## Receive the input in the hooks

Place `input: &OrderInput` immediately before the user parameter. Here `after_create` also takes the saved `&Order` first and returns `laravel::Result<()>`.

Create hooks can request `mutate_before_create(data, input, user)`, `before_create(input, user)` or `after_create(record, input, user)`. The corresponding save hooks can request the input alongside the record. Omit the argument where you don't need it. A missing declaration or a different input type fails compilation.

## Leave an input out of some saves

Edit submits without the toggle. `#[serde(default)]` lets the struct decode that missing member as `false`. The field's `default(true)` sets what the user sees on Create.

Allow for missing members when expressions or access checks exclude them too. A missing required struct member can cause a `400` during decoding.

## Confirm a value typed twice

Set `TextInput::confirmed` on the value you want to store. Give the extra member the same name followed by `_confirmation`. In `CustomerResource`, the two inputs bind to `Customer::email` and `CustomerInput::email_confirmation`.

::include[../../../rust/examples/shop/src/docs/forms/extra_inputs.rs#forms/extra-inputs/2]{meta='title="src/admin/resources/customers.rs"'}

A mismatch puts the error on `email` and stops the write. For a password, name the second member `password_confirmation` and use password entry for both fields.

## Show a value on the edit page

Edit has no record value for an extra input. Supply one in `mutate_before_fill(data, record, user)` before hydration and formatting. View omits the input. On submit, a typed mutation can change what the hook receives.

## Inputs of actions and schema pages

An [action](../actions/modals.md) names its struct as `type Input` and receives it in `handle`. A [schema page](../pages/schema-pages.md) fills its input in `mount` and handles it in `submit`. [Repeater](repeater.md) items can also derive `halogen::Input`. Their data lives in the parent's JSON list.

## What the record never stores

Extra members stay out of write-event changes and import columns. Hooks that run during imports receive the members' serde defaults. Browser drafts can still remember ordinary extra inputs. Password fields stay out of drafts.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
