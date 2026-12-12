---
title: Hidden
description: Carry a value without a visible control or assign it on the server when creating a record.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Hidden
---

Use `form.NewHidden` to carry a value through the browser. Add `FillOnCreateFunc` for a value only the server should choose.

## Usage

Shop records the staff member who took a phone order. The callback returns a pointer because `UserID` can be empty on a web order.

::include[../../../go/examples/shop/docs/forms/hidden/admin/orders.go#forms/hidden/1]{meta='title="admin/orders.go"'}

**Binds to** a field the form can decode. **Checked at boot** if the callback returns `int64` for this nullable column, registration reports `the user_id field fills its column, of type *int64, with a value of type int64`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Browser-carried values](#hiddennew) | [`NewHidden`](https://pkg.go.dev/halogenhq.dev/halogen/form#NewHidden) | `*V` | Carry form input without drawing a control. |
| [Server assignments](#hiddenfill_on_create) | [`FillOnCreateFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#Hidden.FillOnCreateFunc) | `func(context.Context) (V, error)` | Assign the value on create. |
| [Initial value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/form#Hidden.Default) | `any` | Start a create with a fixed value. |
| [Initial value from the user](#default_with) | [`DefaultFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#Hidden.DefaultFunc) | `func(context.Context) (V, error)` | Choose a value for this request. |

See [Field basics](field-basics.md) for labels, access and placement.

## Browser-carried values [#hiddennew]

Treat the value as user input. A direct request can change it, and the field's rules still apply. Shop keeps the original name of a [manual upload](file-upload.md) alongside its storage path.

::include[../../../go/examples/shop/docs/forms/hidden/admin/orders.go#forms/hidden/2]{meta='title="admin/orders.go"'}

## Server assignments [#hiddenfill_on_create]

Read the user from `ctx` in the callback. Halogen ignores any submitted replacement for the assignment and leaves the column alone on update. Use the policy to decide who can read the record.

## Values

A browser field can have a default. A server assignment supplies its own value. Combining them fails at boot with `the user_id field fills its value on create, which no default changes: drop Default`.

### Initial value [#default]

The counter takes pickup orders. A default supplies pickup when a create omits the field. A submitted value can replace it.

::include[../../../go/examples/shop/docs/forms/hidden/admin/orders.go#forms/hidden/3]{meta='title="admin/orders.go"'}

### Initial value from the user [#default_with]

Return a value the column accepts, such as `models.ShippingMethodPickup`. The callback runs for the request. Edit keeps the stored method.

## Testing

Send another user's ID with the order, then check the stored assignment against the signed-in staff member.

::include[../../../go/examples/shop/docs/forms/hidden/tests/orders_test.go#forms/hidden/4]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- How-to: [Control who sees and changes a field](field-authorization.md)
