---
title: ColorPicker
description: Choose a CSS color for a category, offer preset swatches and validate the notation that the storefront reads.
type: reference
related:
  - tables/icon-column
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: ColorPicker
---

`ColorPicker` pairs a text input with a swatch. Type a CSS value or open the swatch to choose the color visually.

## Usage

Shop gives each category a storefront accent. Offer six colors from the store's palette in the category modal. Show the saved value in the list with a [`ColorColumn`](../../tables/icon-column.md#color-column).

::include[../../../rust/examples/shop/docs/forms-fields/src/color_picker.rs#forms/color-picker/1]{meta='title="src/admin/resources/categories.rs" preview="The Headphones category shows #1d4ed8 beside a blue swatch in Color."'}

**Binds to** `String` or `Option<String>`. Clearing an optional accent leaves a crossed swatch. The `Text` bound rejects non-text columns at compile time.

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

| Option | Method | Takes | Effect |
|---|---|---|---|
| [Color notation](#format) | [`format`](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.format) | `ColorFormat` | Set the CSS notation for input and validation. |
| [Transparency](#alpha) | [`alpha`](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.alpha) | None | Include opacity. |
| [Color palette](#swatches) | [`swatches`](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.swatches) | Iterable of CSS colors | Offer preset values. |
| [Initial value](#default) | [`default`](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.default) | `impl Into<String>` | Start Create with a fixed color. |
| [Initial value from the user](#default_with) | [`default_with`](https://docs.rs/halogen/latest/halogen/form/struct.ColorPicker.html#method.default_with) | `Fn(&User) -> S` with `S: Into<String>` | Choose the color for each user. |

## Color

Choose the notation your stylesheet reads. The same server check applies whether the user types a color or picks one.

### Color notation [#format]

Import `halogen::form::ColorFormat`. The default, `Hex`, accepts a value such as `#1d4ed8`. The other choices are `Rgb`, `Hsl` and `Oklch`. For a theme that uses OKLCH, accept a value such as `oklch(0.546 0.245 262.88)`.

::include[../../../rust/examples/shop/docs/forms-fields/src/color_picker.rs#forms/color-picker/3]{meta='title="src/admin/resources/categories.rs"'}

### Transparency [#alpha]

Call `alpha` to add an opacity slider. Keep the alpha channel when passing the saved CSS color to the storefront.

### Color palette [#swatches]

Give `swatches` colors in the field's notation. This category editor offers blue, green and orange. Users can still type other valid hex colors.

::include[../../../rust/examples/shop/docs/forms-fields/src/color_picker.rs#forms/color-picker/4]{meta='title="src/admin/resources/categories.rs"'}

## Values

The Create form can suggest a color. Edit shows the category's stored accent.

### Initial value [#default]

Start a category with Shop's blue accent. On Create, the server also uses this value if the request omits the writable field.

::include[../../../rust/examples/shop/docs/forms-fields/src/color_picker.rs#forms/color-picker/5]{meta='title="src/admin/resources/categories.rs" preview="Color starts with #1d4ed8 and a blue swatch on Create."'}

### Initial value from the user [#default_with]

Use `default_with` to read the signed-in user's preference. Return CSS text in the notation selected for this field.

## Testing

Try saving `orange` in a hex field. The server reports **The color field must be a valid hexadecimal color.** This [form test](../testing/forms.md) checks that rejection, saves `#ea580c` and reads the category back.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/color_picker.rs#forms/color-picker/6]{meta='title="tests/categories.rs"'}

## See also

- [Field basics](field-basics.md) covers labels and help text.
- [Validation rules](validation-rules.md) lists color errors.
- [Form values and their lifecycle](form-state.md) explains defaults.
- [Validate input](validation.md) covers request validation.
