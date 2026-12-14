---
title: ColorPicker
description: ColorPicker edits a CSS color through a text input and visual picker.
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

`ColorPicker` lets the user type a CSS colour or pick one visually.

## Usage

`CategoryResource` defines six store accents in `PALETTE`. Its modal offers those swatches for `Category::color` and its table uses `ColorColumn` to show the saved **Accent**.

::include[../../../rust/examples/shop/docs/forms-fields/src/color_picker.rs#forms/color-picker/1]{meta='title="src/admin/resources/categories.rs" preview="A category’s form with its name, its slug and a Color field showing its hex value beside a swatch."'}

**Binds to:** `String` and `Option<String>`.

**Compiles only on:** columns implementing `Text`. Open the swatch to adjust hue and colour. Clearing a nullable value leaves a crossed swatch.

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a text field can't edit a column of type `bool`
   --> src/admin/resources/products.rs:6:26
    |
  6 |         ColorPicker::new(Product::featured),
    |         ---------------- ^^^^^^^^^^^^^^^^^ this column isn't text
    |         |
    |         required by a bound introduced by this call
    |
    = help: the trait `halogen::Text` is not implemented for `bool`
    = note: text fields and modifiers take a `String`, `Option<String>` or `PasswordHash` column; use `Toggle` for `bool` and `DateTimePicker` for `Timestamp`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Color notation](#format) | `format` | `ColorFormat` | Choose a CSS notation. |
| [Transparency](#alpha) | `alpha` |  | Include transparency. |
| [Color palette](#swatches) | `swatches` | colors as CSS text | Offer preset colours. |
| [Initial value](#default) | `default` | `impl Into<String>` | Start with a fixed colour. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Choose a colour for the user. |

See [Field basics](field-basics.md) for shared options and [Validation rules](validation-rules.md) for error messages.

## Color

The chosen notation determines the channels the user edits and the text the server accepts. Hex is the default. An invalid hex value gives “The color field must be a valid hexadecimal color.”

### Color notation [#format]

Import `ColorFormat` from `halogen::form`. Choose `Hex`, `Rgb`, `Hsl` or `Oklch`. This category field accepts OKLCH values such as `oklch(0.546 0.245 262.88)`.

::include[../../../rust/examples/shop/docs/forms-fields/src/color_picker.rs#forms/color-picker/3]{meta='title="src/admin/resources/products.rs"'}

[`format` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.format)

### Transparency [#alpha]

`alpha` adds a slider for opacity and includes the alpha channel in the saved CSS value.

[`alpha` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.alpha)

### Color palette [#swatches]

Give `swatches` colours in the picker's notation. This shorter palette offers blue, green and orange below the picker.

::include[../../../rust/examples/shop/docs/forms-fields/src/color_picker.rs#forms/color-picker/4]{meta='title="src/admin/resources/products.rs"'}

[`swatches` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.swatches)

## Values

Defaults apply on Create. Edit shows the stored accent.

### Initial value [#default]

Start the category at blue. The same hex value fills an omitted writable field on Create.

::include[../../../rust/examples/shop/docs/forms-fields/src/color_picker.rs#forms/color-picker/5]{meta='title="src/admin/resources/products.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.default)

### Initial value from the user [#default_with]

`default_with` receives the panel user. Return text in the chosen notation that the column can decode.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.default_with)

## Testing

With the hex picker registered, the [test](../testing/forms.md) submits two values as an admin. It checks the error for `orange`, saves `#ea580c` and verifies the reloaded category.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/color_picker.rs#forms/color-picker/6]{meta='title="tests/categories.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
