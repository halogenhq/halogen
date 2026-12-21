---
title: Checkbox
description: Save a boolean, choose how the box starts on Create and require an explicit answer before an action runs.
type: reference
related:
  - forms/field-basics
  - forms/validation
  - forms/checkbox-list
  - testing/forms
prerequisites:
  - forms/form-state
filament: Checkbox
---

Use `Checkbox` for one yes or no decision. Use [CheckboxList](checkbox-list.md) when the user can select several options.

## Usage

On an order, **Gift wrap** tells the packer to leave prices off the packing slip. The helper text explains this choice where the team makes it.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox.rs#forms/checkbox/1]{meta='title="src/admin/resources/orders.rs" preview="Order 10263 for Ethan Carter has Gift wrap checked beside the order details."'}

Bind the field to a `bool` column or action input. The `Boolean` bound catches a mismatch such as passing `Order::notes`, an optional string.

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a boolean component can't show a column of type `Option<String>`
   --> src/admin/resources/orders.rs:6:23
    |
  6 |         Checkbox::new(Order::notes),
    |         ------------- ^^^^^^^^^^^^ this column isn't `bool`
    |         |
    |         required by a bound introduced by this call
    |
    = help: the trait `halogen::Boolean` is not implemented for `Option<String>`
    = note: `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

</details>

## Options

| Option | Method | Takes | Effect |
|---|---|---|---|
| [Initial value](#default) | [`default`](https://docs.rs/halogen/latest/halogen/form/struct.Checkbox.html#method.default) | `bool` | Set the starting value on Create. |
| [Initial value from the user](#default_with) | [`default_with`](https://docs.rs/halogen/latest/halogen/form/struct.Checkbox.html#method.default_with) | `Fn(&User) -> bool` | Choose a default for this user. |
| [Required agreement](#accepted) | [`accepted`](https://docs.rs/halogen/latest/halogen/form/struct.Checkbox.html#method.accepted) | None | Require a checked box. |
| [Required refusal](#declined) | [`declined`](https://docs.rs/halogen/latest/halogen/form/struct.Checkbox.html#method.declined) | None | Require a clear box. |

## Values

Checking the box sends `true`. Clearing it sends `false`. Edit starts with the saved value. Create starts unchecked unless you set a default.

### Initial value [#default]

For a shop that wraps most orders, start **Gift wrap** checked. The preview opens on Create with no stored order. Clear the box to opt out for this parcel.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox.rs#forms/checkbox/3]{meta='title="src/admin/resources/orders.rs" preview="Gift wrap starts checked on the Create form."'}

If the create request omits a writable checkbox, the server uses its default. Sending `false` explicitly overrides `true`.

### Initial value from the user [#default_with]

Pass `Checkbox::default_with` a closure that takes the signed-in user and returns a `bool`. For example, use the team member's packing preference to initialize the field.

## Rules

A default suggests an answer. A [validation rule](validation-rules.md) rejects an answer even in a direct request. Combining `accepted` and `declined` panics when the field is built.

### Required agreement [#accepted]

Shop requires the team to confirm a refund before cancelling a pending or processing order. `accepted` checks the confirmation before the handler runs. The action changes the order status. The team processes the refund separately.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox.rs#forms/checkbox/4]{meta='title="src/admin/actions/cancel_order.rs"'}

### Required refusal [#declined]

Use `declined` when the action may proceed only if the answer is false. The server rejects a checked box.

## Testing

This [form test](../testing/forms.md) submits the order's required fields and `gift_wrap` as a staff member. Reload the order after the redirect to check what the application saved.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/checkbox.rs#forms/checkbox/5]{meta='title="tests/orders.rs"'}

## See also

- [Field basics](field-basics.md) covers labels and helper text.
- [Form values and their lifecycle](form-state.md) explains how defaults reach the form.
- [Validate input](validation.md) covers server checks.
- [Control field access](../../users-and-access/authorization.md#field-authorization) covers who can read and edit the value.
