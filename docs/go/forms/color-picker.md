---
title: ColorPicker
description: Choose a CSS color for a category, offer a palette and validate the stored notation.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: ColorPicker
---

`form.NewColorPicker` pairs a text input with a swatch. Open the swatch to pick a hue and shade.

## Usage

Shop offers the store's colors as starting points for a shelf accent.

::include[../../../go/examples/shop/docs/forms/color-picker/admin/categories.go#forms/color-picker/1]{meta='title="admin/categories.go"'}

**Binds to** text such as `string` or `*string`. A nullable field can be cleared, and the crossed swatch shows the empty value.

**Checked at boot:** a text column. A picker over the product's `Featured` flag stops the boot with `the featured color picker writes CSS text, which its column, of type bool, can't hold: use a string column`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Color notation](#format) | [`Format`](https://pkg.go.dev/halogenhq.dev/halogen/form#ColorPicker.Format) | `schema.ColorFormat` | Choose the stored notation. |
| [Transparency](#alpha) | [`Alpha`](https://pkg.go.dev/halogenhq.dev/halogen/form#ColorPicker.Alpha) | None | Show the transparency slider. |
| [Color palette](#swatches) | [`Swatches`](https://pkg.go.dev/halogenhq.dev/halogen/form#ColorPicker.Swatches) | `...string` | Offer preset colors. |
| [Initial value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/form#ColorPicker.Default) | `string` | Start a create with a fixed color. |
| [Initial value from the user](#default_with) | [`DefaultFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#ColorPicker.DefaultFunc) | `func(context.Context) (string, error)` | Choose a color for the request. |

[Field basics](field-basics.md) covers labels, access and placement, and [Validation rules](validation-rules.md) lists the color rules' messages.

## Color

Pick a notation that suits the stylesheet that reads the value. Typing into the field and using the picker lead to the same validation on save.

### Color notation [#format]

The default is `schema.ColorFormatHex`, such as `#1d4ed8`, which Laravel for Go's `hex_color` rule checks. `schema.ColorFormatRGB`, `schema.ColorFormatHSL` and `schema.ColorFormatOKLCH` store functional notation. The server refuses a color in another notation, a functional one with **The color field must be a valid color.**

::include[../../../go/examples/shop/docs/forms/color-picker/admin/categories.go#forms/color-picker/3]{meta='title="admin/categories.go"'}

### Transparency [#alpha]

`Alpha` adds a slider that sets the color's transparency. Store the whole CSS value, so the page that reads it draws the same opacity.

### Color palette [#swatches]

`Swatches` offers colors in the field's notation, and each call adds to them. Users can still enter a color outside the palette.

::include[../../../go/examples/shop/docs/forms/color-picker/admin/categories.go#forms/color-picker/4]{meta='title="admin/categories.go"'}

## Values

A default applies to a writable field on Create, including an omitted input. Edit starts with the stored accent.

### Initial value [#default]

Start with the store's blue when a category has no accent of its own at creation.

::include[../../../go/examples/shop/docs/forms/color-picker/admin/categories.go#forms/color-picker/5]{meta='title="admin/categories.go"'}

### Initial value from the user [#default_with]

`DefaultFunc` returns CSS text in the configured format. It can read the signed-in user from `ctx`, and its error fails the request. A field with both `Default` and `DefaultFunc` stops the boot.

## Testing

Try a named color in a hex field, then save its hex value and read the category back. A simple resource returns to the list that submitted the change. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/color-picker/tests/categories_test.go#forms/color-picker/6]{meta='title="tests/categories_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
