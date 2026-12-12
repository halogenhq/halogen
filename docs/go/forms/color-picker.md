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

**Binds to** text such as `string` or `*string`. A nullable field can be cleared. The crossed swatch indicates an empty value.

**Checked at boot** using the product's `Featured` flag gives `the featured color picker writes CSS text, which its column, of type bool, can't hold: use a string column`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Color notation](#format) | [`Format`](https://pkg.go.dev/halogenhq.dev/halogen/form#ColorPicker.Format) | `schema.ColorFormat` | Choose the stored notation. |
| [Transparency](#alpha) | [`Alpha`](https://pkg.go.dev/halogenhq.dev/halogen/form#ColorPicker.Alpha) | none | Show the transparency slider. |
| [Color palette](#swatches) | [`Swatches`](https://pkg.go.dev/halogenhq.dev/halogen/form#ColorPicker.Swatches) | `...string` | Offer a palette. |
| [Initial value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/form#ColorPicker.Default) | `string` | Start a create with a fixed value. |
| [Initial value from the user](#default_with) | [`DefaultFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#ColorPicker.DefaultFunc) | `func(context.Context) (string, error)` | Choose a value for this request. |

See [Field basics](field-basics.md) for labels, access and placement.

## Color

Pick a notation that suits the stylesheet that consumes the value. Typing into the field and using the picker lead to the same validation on save.

### Color notation [#format]

The default is `schema.ColorFormatHex`, for example `#1d4ed8`. Use `schema.ColorFormatRGB`, `schema.ColorFormatHSL` or `schema.ColorFormatOKLCH` for functional notation. The server checks the selected format.

::include[../../../go/examples/shop/docs/forms/color-picker/admin/categories.go#forms/color-picker/3]{meta='title="admin/categories.go"'}

### Transparency [#alpha]

Enable `Alpha` to let the user include transparency in the color. Store the complete CSS value so the page can draw the same opacity.

### Color palette [#swatches]

Supply colors in the field's notation. Each call adds swatches. Users can still enter a color outside the palette.

::include[../../../go/examples/shop/docs/forms/color-picker/admin/categories.go#forms/color-picker/4]{meta='title="admin/categories.go"'}

## Values

Defaults apply to writable fields on Create, including omitted inputs. Edit starts with the stored accent.

### Initial value [#default]

Use the store's blue when a category has no accent of its own at creation.

::include[../../../go/examples/shop/docs/forms/color-picker/admin/categories.go#forms/color-picker/5]{meta='title="admin/categories.go"'}

### Initial value from the user [#default_with]

Return CSS text in the configured format. The callback can read the current user from `ctx`. A callback error fails the request.

## Testing

Try a named color in a hex field, then save its hex value and read the category back. Simple resources return to the list that submitted the change.

::include[../../../go/examples/shop/docs/forms/color-picker/tests/categories_test.go#forms/color-picker/6]{meta='title="tests/categories_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- How-to: [Control who sees and changes a field](field-authorization.md)
