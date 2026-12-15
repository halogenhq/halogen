---
title: Toggle
description: Toggle writes a boolean through an on/off switch.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Toggle
---

`Toggle` writes a boolean through an on/off switch.

## Usage

`form.NewToggle` takes a pointer to a field of the model that the resource's form function receives:

::include[../../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/1]{meta='title="admin/products.go"'}

**Binds to:** a `bool` field.

**Compiles only on:** a `bool` field, since `form.NewToggle` takes a `*bool`. The switch starts off on the Create page, and a create writes `false` when the request leaves the field out, unless a default turns it on. The server refuses a value that isn't a boolean. A column that may hold no value needs a third state, which belongs in a select or a radio group.

<details>
<summary>Compiler rejection</summary>

`go build` refuses Shop's products with a toggle over a product's name:

```text
admin/products.go:40:20: cannot use &p.Name (value of type *string) as *bool value in argument to form.NewToggle
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Initial value](#default) | `Default` | `bool` | Use a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `DefaultFunc` | `func(ctx context.Context) (bool, error)` | Compute the Create value for the request, such as for the user on `ctx`. |
| [Active icon](#on_icon) | `OnIcon` | `schema.Icon` | Draw the icon inside the switch while it is on. |
| [Inactive icon](#off_icon) | `OffIcon` | `schema.Icon` | Draw the icon inside the switch while it is off. |
| [Active color](#on_color) | `OnColor` | `schema.Color` | Color the switch while it is on; the default is `schema.ColorPrimary`. |
| [Inactive color](#off_color) | `OffColor` | `schema.Color` | Color the switch while it is off; the default is `schema.ColorGray`. |
| [Label above the switch](#without_inline) | `WithoutInline` | nothing | Move the label above the switch. |
| [Required agreement](#accepted) | `Accepted` | nothing | Require the switch on and mark the control required. |
| [Required refusal](#declined) | `Declined` | nothing | Require the switch off, on the server. |

The setters that every field shares, such as `Label`, `HelperText`, `ColumnSpanFull` and `VisibleFor`, are in the [form package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/form). `Rules` adds any of Laravel for Go's [validation rules](https://laravel.com/go/docs/0.x/validation).

## Values

The Create page starts from the default, and the Edit page shows the stored value. A default fills an omitted create value only when the user may write the field.

### Initial value [#default]

`Default` sets the value that the Create page starts with, which a create also writes when the request leaves the field out. The Edit page shows the stored value.

::include[../../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/3]{meta='title="admin/products.go"'}

[`Toggle.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Toggle.Default)

### Initial value from the user [#default_with]

`DefaultFunc` computes the Create value for each request from its context, where `auth.User[models.User](ctx)` reads the signed-in user. An error that it returns fails the request. Its result type must be one that the field's column takes, and a field with both `Default` and `DefaultFunc` stops the boot.

::include[../../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/4]{meta='title="admin/products.go"'}

[`Toggle.DefaultFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Toggle.DefaultFunc)

## Look

These options change how the switch looks. They don't change the value that the record stores.

### Active icon [#on_icon]

`OnIcon` draws the icon in the switch's thumb while the switch is on. Pass one of the [built-in icons](../panels/icons.md#built-in-names), such as `schema.IconStar`, or a custom one.

[`Toggle.OnIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Toggle.OnIcon)

### Inactive icon [#off_icon]

`OffIcon` draws the icon in the switch's thumb while the switch is off. With both set, the thumb shows which state the switch is in without its color:

::include[../../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/5]{meta='title="admin/products.go"'}

[`Toggle.OffIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Toggle.OffIcon)

### Active color [#on_color]

`OnColor` colors the switch with a semantic color while it is on. The default is `schema.ColorPrimary`.

[`Toggle.OnColor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Toggle.OnColor)

### Inactive color [#off_color]

`OffColor` colors the switch while it is off. The default is `schema.ColorGray`. Shop colors a featured product's switch green and any other red:

::include[../../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/6]{meta='title="admin/products.go"'}

[`Toggle.OffColor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Toggle.OffColor)

### Label above the switch [#without_inline]

The label sits beside the switch. `WithoutInline` moves it above the switch, as other fields place theirs:

::include[../../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/7]{meta='title="admin/products.go"'}

[`Toggle.WithoutInline` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Toggle.WithoutInline)

## Rules

The rules run on every write, including a request that never shows the switch.

### Required agreement [#accepted]

`Accepted` requires the switch on, with Laravel for Go's `accepted` rule, and marks the control required. Setting `Declined` beside it stops the boot.

[`Toggle.Accepted` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Toggle.Accepted)

### Required refusal [#declined]

`Declined` requires the switch off, with the `declined` rule, on the server. Setting `Accepted` beside it stops the boot.

[`Toggle.Declined` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Toggle.Declined)

## Testing

Send the value that the user switches to, then read the record to check what was saved. A save goes back to the record's edit page, which [Laravel for Go's testing guide](https://laravel.com/go/docs/0.x/testing) asserts with `AssertRedirect`:

::include[../../../go/examples/shop/docs/forms/toggle/tests/products_test.go#forms/toggle/8]{meta='title="tests/products_test.go"'}

## See also

- Reference: [CheckboxList](checkbox-list.md)
- Reference: [Slider](slider.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Reference: [Flash data, validation and errors](../../shared/flash-and-errors.md)
