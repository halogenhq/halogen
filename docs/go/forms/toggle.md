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

**Compiles only on:** a `bool` field, since `form.NewToggle` takes a `*bool`. The switch starts off on the Create page, and a create writes `false` when the request leaves the field out, unless a default turns it on. The server refuses a value that isn't a boolean. For a choice that also allows an empty value, use a [select](select.md) or a radio group.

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
| [Initial value](#default) | `Default` | `bool` | Start a create on or off. |
| [Initial value from the user](#default_with) | `DefaultFunc` | `func(ctx context.Context) (bool, error)` | Compute the Create value for the request. |
| [Active icon](#on_icon) | `OnIcon` | `schema.Icon` | Draw the icon inside the switch while it is on. |
| [Inactive icon](#off_icon) | `OffIcon` | `schema.Icon` | Draw the icon inside the switch while it is off. |
| [Active color](#on_color) | `OnColor` | `schema.Color` | Color the switch while it is on. |
| [Inactive color](#off_color) | `OffColor` | `schema.Color` | Color the switch while it is off. |
| [Label above the switch](#without_inline) | `WithoutInline` | None | Move the label above the switch. |
| [Required agreement](#accepted) | `Accepted` | None | Require the switch on and mark the control required. |
| [Required refusal](#declined) | `Declined` | None | Require the switch off, on the server. |

[Field basics](field-basics.md) covers the setters that every field shares, such as `Label`, `HelperText` and `VisibleFor`, and [Validation rules](validation-rules.md) the messages of `Accepted` and `Declined`. `Rules` adds any of Laravel for Go's [validation rules](https://laravel.com/go/docs/0.x/validation).

## Values

The Create page starts from the default, and the Edit page shows the stored value. A default fills an omitted create value only when the user may write the field.

### Initial value [#default]

`Default` sets the value that the Create page starts with, which a create also writes when the request leaves the field out.

::include[../../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/3]{meta='title="admin/products.go"'}

[`Toggle.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Toggle.Default)

### Initial value from the user [#default_with]

`DefaultFunc` computes the Create value for each request from its context, where `auth.User[models.User](ctx)` reads the signed-in user. An error that it returns fails the request. Its result type must be one that the field's column takes, and a field with both `Default` and `DefaultFunc` stops the boot.

::include[../../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/4]{meta='title="admin/products.go"'}

[`Toggle.DefaultFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Toggle.DefaultFunc)

## Look

These options change how the switch looks and leave the stored value alone.

### Active icon [#on_icon]

`OnIcon` draws the icon in the switch's thumb while the switch is on. It takes one of the [built-in icons](../panels/icons.md#built-in-names), such as `schema.IconStar`, or a custom one.

[`Toggle.OnIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Toggle.OnIcon)

### Inactive icon [#off_icon]

`OffIcon` draws the icon in the switch's thumb while the switch is off. With both set, the thumb shows the switch's state without its color:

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

The label sits beside the switch. `WithoutInline` moves it above the switch, where other fields place theirs:

::include[../../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/7]{meta='title="admin/products.go"'}

[`Toggle.WithoutInline` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Toggle.WithoutInline)

## Rules

The rules run on every write, including a request that never shows the switch. Setting both stops the boot with `a toggle can't require both on and off: keep Accepted or Declined`.

### Required agreement [#accepted]

`Accepted` requires the switch on, with Laravel for Go's `accepted` rule, and marks the control required.

[`Toggle.Accepted` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Toggle.Accepted)

### Required refusal [#declined]

`Declined` requires the switch off, with the `declined` rule, on the server.

[`Toggle.Declined` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Toggle.Declined)

## Testing

Send the value that the user switches to, then read the record to check what was saved. A save goes back to the record's Edit page, which [Laravel for Go's testing guide](https://laravel.com/go/docs/0.x/testing) asserts with `AssertRedirect`. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/toggle/tests/products_test.go#forms/toggle/8]{meta='title="tests/products_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
