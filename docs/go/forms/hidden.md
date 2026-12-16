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

Use `form.NewHidden` to carry a value through the browser. Add `FillOnCreateFunc` for a value that only the server chooses.

## Usage

Shop records the staff member who took a phone order. The callback returns a pointer because `UserID` can be empty on a web order.

::include[../../../go/examples/shop/docs/forms/hidden/admin/orders.go#forms/hidden/1]{meta='title="admin/orders.go"'}

**Binds to** a field that the form can decode.

**Checked at boot:** the type that the callback returns. An `int64` for this nullable column stops the boot with `the user_id field fills its column, of type *int64, with a value of type int64`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Browser-carried values](#hiddennew) | [`NewHidden`](https://pkg.go.dev/halogenhq.dev/halogen/form#NewHidden) | `*V` | Carry form input without drawing a control. |
| [Server assignments](#hiddenfill_on_create) | [`FillOnCreateFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#Hidden.FillOnCreateFunc) | `func(context.Context) (V, error)` | Assign the value on create. |
| [Initial value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/form#Hidden.Default) | A value of the column's type | Start a create with a fixed value. |
| [Initial value from the user](#default_with) | [`DefaultFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#Hidden.DefaultFunc) | `func(context.Context) (V, error)` | Choose a value for the request. |

[Field basics](field-basics.md) covers the setters that every field shares. Apply [validation rules](validation-rules.md) to what the browser carries.

## Browser-carried values [#hiddennew]

Treat the value as user input. A direct request can change it, and the field's rules still apply. Shop keeps the original name of a [manual upload](file-upload.md) beside its storage path.

::include[../../../go/examples/shop/docs/forms/hidden/admin/orders.go#forms/hidden/2]{meta='title="admin/orders.go"'}

## Server assignments [#hiddenfill_on_create]

`FillOnCreateFunc` reads the user from `ctx` and returns the value that a create writes. Halogen ignores any value that the request sends for the field, the form never sends it, and an update leaves the column alone. The policy decides who can read the record.

## Values

A browser-carried field can have a default. A server assignment supplies its own value, and a default beside it stops the boot with `the user_id field fills its value on create, which no default changes: drop Default`.

### Initial value [#default]

The counter takes pickup orders. A default supplies pickup when a create leaves the field out, and a submitted value replaces it.

::include[../../../go/examples/shop/docs/forms/hidden/admin/orders.go#forms/hidden/3]{meta='title="admin/orders.go"'}

### Initial value from the user [#default_with]

`DefaultFunc` returns a value that the column accepts, such as `models.ShippingMethodPickup`, for each request. Edit keeps the stored method.

## Testing

Send another user's ID with the order, then check the stored assignment against the signed-in staff member. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/hidden/tests/orders_test.go#forms/hidden/4]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
