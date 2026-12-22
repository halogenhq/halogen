---
title: Color Picker
description: Let your team pick a color or type its code.
type: reference
related:
  - forms/fields
  - forms/text-input
  - forms/validation
filament: ColorPicker
api:
  rust: halogen::form::ColorPicker
  go: halogenhq.dev/halogen/form.ColorPicker
---

## Introduction

A color picker lets your team choose a color and saves its code in a text column:

::include[../../rust/examples/shop/docs/forms-fields/src/slider/color_picker.rs#forms/slider/color-picker-1]{meta='title="src/admin/resources/categories.rs" preview="An open Color picker with blue chosen and the input holding #1d4ed8."'}

::include[../../go/examples/shop/docs/forms/slider/color-picker/admin/categories.go#forms/slider/color-picker-1]{meta='title="admin/categories.go"'}

The square in the input opens the picker. If someone already knows the code, they may type it instead.

By default, Halogen saves a hexadecimal code such as `#1d4ed8`. The server rejects text that isn't a color in that format. If the column is nullable, the input also has a button to clear the color.

Like every field, a color picker has methods for its [label, help and required mark](fields.md).

## Changing the format

You may save the color in another notation using the :rust[`format`]:go[`Format`] method. In this example, the store's theme expects OKLCH:

::include[../../rust/examples/shop/docs/forms-fields/src/slider/color_picker.rs#forms/slider/color-picker-3]{meta='title="src/admin/resources/categories.rs" preview="A Color input holding oklch(0.488 0.243 264.376)."'}

::include[../../go/examples/shop/docs/forms/slider/color-picker/admin/categories.go#forms/slider/color-picker-3]{meta='title="admin/categories.go"'}

These are the formats you may choose:

| Format | Rust | Go | Example |
|---|---|---|---|
| Hexadecimal | `ColorFormat::Hex` | `ColorFormatHex` | `#f59e0b` |
| RGB | `ColorFormat::Rgb` | `ColorFormatRGB` | `rgb(245 158 11)` |
| HSL | `ColorFormat::Hsl` | `ColorFormatHSL` | `hsl(37.69 92.13% 50.2%)` |
| OKLCH | `ColorFormat::Oklch` | `ColorFormatOKLCH` | `oklch(0.7686 0.1647 70.08)` |

:go[The constants are in the `schema` package.] A picker takes one format and rejects the others.

## Choosing transparency

If the color may be see-through, add a slider for its transparency using :rust[`alpha`]:go[`Alpha`]:

::include[../../rust/examples/shop/docs/forms-fields/src/slider/color_picker.rs#forms/slider/color-picker-alpha]{meta='title="src/admin/resources/categories.rs" preview="An open Color picker with a second slider for transparency, holding #1d4ed880."'}

::include[../../go/examples/shop/docs/forms/slider/color-picker/admin/categories.go#forms/slider/color-picker-alpha]{meta='title="admin/categories.go"'}

The transparency becomes part of the code, as in `#1d4ed880` or `rgb(29 78 216 / 0.5)`. Without this method, the picker only offers solid colors, but the server still accepts a transparent one.

## Suggesting colors

If your store has its own palette, you may show those colors in the picker using :rust[`swatches`]:go[`Swatches`]:

::include[../../rust/examples/shop/docs/forms-fields/src/slider/color_picker.rs#forms/slider/color-picker-4]{meta='title="src/admin/resources/categories.rs" preview="An open Color picker with blue, green and orange swatches at the bottom."'}

::include[../../go/examples/shop/docs/forms/slider/color-picker/admin/categories.go#forms/slider/color-picker-4]{meta='title="admin/categories.go"'}

Your team may choose a swatch with one click. They may still pick any other color.

## Setting a default value

You may start the create page with a color using the :rust[`default`]:go[`Default`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/slider/color_picker.rs#forms/slider/color-picker-5]{meta='title="src/admin/resources/categories.rs" preview="A Color input filled with #1d4ed8 on the create page."'}

::include[../../go/examples/shop/docs/forms/slider/color-picker/admin/categories.go#forms/slider/color-picker-5]{meta='title="admin/categories.go"'}

If the color depends on who opens the form, pass a function to :rust[`default_with`]:go[`DefaultFunc`]. You may read about [defaults](fields.md#setting-a-default) on the fields page.

## Available methods

A color picker also has the [methods fields share](fields.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Color | `ColorPicker::new` | `NewColorPicker` | Pick a color and save its code. |
| Notation | `format` | `Format` | Save RGB, HSL or OKLCH instead of hexadecimal. |
| Transparency | `alpha` | `Alpha` | Show a slider for transparency. |
| Palette | `swatches` | `Swatches` | Suggest colors in the picker. |
| Initial value | `default`, `default_with` | `Default`, `DefaultFunc` | Prefill the create page. |
