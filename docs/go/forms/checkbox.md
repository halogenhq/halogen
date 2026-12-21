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

Use `form.NewCheckbox` for one yes or no decision. Use [CheckboxList](checkbox-list.md) when the user can select several options.

## Usage

On an order, **Gift wrap** tells the packer to leave prices off the packing slip. The helper text explains this choice where the team makes it.

::include[../../../go/examples/shop/docs/forms/checkbox/admin/orders.go#forms/checkbox/1]{meta='title="admin/orders.go"'}

Pass a pointer to a `bool` field on the model or action input. The compiler rejects a pointer to a string or a nullable boolean.

## Options

| Option | Method | Takes | Effect |
|---|---|---|---|
| [Initial value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/form#Checkbox.Default) | `bool` | Set the starting value on Create. |
| [Initial value from the user](#default_with) | [`DefaultFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#Checkbox.DefaultFunc) | `func(context.Context) (bool, error)` | Choose a default for this user. |
| [Required agreement](#accepted) | [`Accepted`](https://pkg.go.dev/halogenhq.dev/halogen/form#Checkbox.Accepted) | None | Require a checked box. |
| [Required refusal](#declined) | [`Declined`](https://pkg.go.dev/halogenhq.dev/halogen/form#Checkbox.Declined) | None | Require a clear box. |

## Values

Checking the box sends `true`. Clearing it sends `false`. Edit starts with the saved value. Create starts unchecked unless you set a default.

### Initial value [#default]

For a shop that wraps most orders, start **Gift wrap** checked. The preview opens on Create with no stored order. Clear the box to opt out for this parcel.

::include[../../../go/examples/shop/docs/forms/checkbox/admin/orders.go#forms/checkbox/3]{meta='title="admin/orders.go"'}

If the create request omits a writable checkbox, the server uses its default. Sending `false` explicitly overrides `true`.

### Initial value from the user [#default_with]

Use `DefaultFunc` to read the signed-in user from the request context. Return the boolean and any error. Registration fails if you also set `Default`. For example, use the team member's packing preference to initialize the field.

## Rules

A default suggests an answer. A [validation rule](validation-rules.md) rejects an answer even in a direct request. Combining the rules stops registration with `a checkbox can't require both checked and unchecked: keep Accepted or Declined`.

### Required agreement [#accepted]

Shop requires the team to confirm a refund before cancelling a pending or processing order. `Accepted` checks the confirmation before the handler runs. The action changes the order status. The team processes the refund separately.

::include[../../../go/examples/shop/docs/forms/checkbox/admin/cancel_order.go#forms/checkbox/4]{meta='title="admin/cancel_order.go"'}

### Required refusal [#declined]

Use `Declined` when the action may proceed only if the answer is false. The server rejects a checked box.

## Testing

This [form test](../testing/forms.md) submits the order's required fields and `gift_wrap` as a staff member. Reload the order after the redirect to check what the application saved.

::include[../../../go/examples/shop/docs/forms/checkbox/tests/orders_test.go#forms/checkbox/5]{meta='title="tests/orders_test.go"'}

## See also

- [Field basics](field-basics.md) covers labels and helper text.
- [Form values and their lifecycle](form-state.md) explains how defaults reach the form.
- [Validate input](validation.md) covers server checks.
- [Control field access](../../users-and-access/authorization.md#field-authorization) covers who can read and edit the value.
