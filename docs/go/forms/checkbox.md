---
title: Checkbox
description: A checkbox records a yes or no answer, such as whether to wrap an order.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Checkbox
---

Use `form.NewCheckbox` for a single choice that the user turns on or off. For several independent options in one list, use [CheckboxList](checkbox-list.md).

## Usage

Shop asks the packer to leave prices off the packing slip for a gift.

::include[../../../go/examples/shop/docs/forms/checkbox/admin/orders.go#forms/checkbox/1]{meta='title="admin/orders.go"'}

**Binds to** a `bool` on the model or an action input. The constructor takes a `*bool`, so Go rejects `&o.Notes` and nullable booleans at compile time.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Initial value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/form#Checkbox.Default) | `bool` | Start a create checked or unchecked. |
| [Initial value from the user](#default_with) | [`DefaultFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#Checkbox.DefaultFunc) | `func(context.Context) (bool, error)` | Choose a starting value for the request. |
| [Required agreement](#accepted) | [`Accepted`](https://pkg.go.dev/halogenhq.dev/halogen/form#Checkbox.Accepted) | None | Require a checked box. |
| [Required refusal](#declined) | [`Declined`](https://pkg.go.dev/halogenhq.dev/halogen/form#Checkbox.Declined) | None | Require an unchecked box. |

[Field basics](field-basics.md) covers labels, access and placement, and [Validation rules](validation-rules.md) lists the messages of `Accepted` and `Declined`.

## Values

An unchecked box sends `false`. On Create, an omitted writable box starts unchecked unless you supply a default. Edit shows the saved value.

### Initial value [#default]

Start with **Gift wrap** checked when most parcels are gifts. The user can still clear the box.

::include[../../../go/examples/shop/docs/forms/checkbox/admin/orders.go#forms/checkbox/3]{meta='title="admin/orders.go"'}

### Initial value from the user [#default_with]

`DefaultFunc` reads the signed-in user from the request's context. Return a `bool` and propagate any error. A field with both `Default` and `DefaultFunc` stops the boot.

## Rules

Choose the rule that matches the decision. Combining the two stops the boot with `a checkbox can't require both checked and unchecked: keep Accepted or Declined`.

### Required agreement [#accepted]

`Accepted` requires a checked box, for a step that the user must confirm before continuing. The control shows a required mark. The server checks the answer before it calls the handler.

Shop asks the team to confirm the refund before cancelling an order.

::include[../../../go/examples/shop/docs/forms/checkbox/admin/cancel_order.go#forms/checkbox/4]{meta='title="admin/cancel_order.go"'}

### Required refusal [#declined]

`Declined` rejects a checked box on the server. Use it when the statement must be false for the action to proceed.

## Testing

Check the saved order after a member of staff selects **Gift wrap**. A successful redirect alone can't tell you which value the order kept. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/checkbox/tests/orders_test.go#forms/checkbox/5]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- How-to: [Control who sees and changes a field](field-authorization.md)
