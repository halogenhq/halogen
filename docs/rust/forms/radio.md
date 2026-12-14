---
title: Radio
description: Radio presents a single choice as a visible group of labelled options.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Radio
---

`Radio` keeps all the choices in sight and lets the user pick one.

## Usage

In `OrderResource`, the shipping method starts at `ShippingMethod::Standard`. Import `HasDescription` to put each method's explanation below its label.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form ending in three shipping methods, Standard, Express and Pickup, each with its delivery time, and Express chosen."'}

**Binds to:** text, numbers, enums and booleans, including nullable scalar values.

**Compiles only on:** a boolean column for `boolean` or a `HasOptions` value for `enum_options`. A list stops boot with “the `newsletters` radio chooses one value, but its column holds a list: use a multiple select”.

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a boolean component can't show a column of type `OrderStatus`
   --> src/admin/resources/orders.rs:6:35
    |
  6 |         Radio::new(Order::status).boolean(),
    |                                   ^^^^^^^ this column isn't `bool`
    |
    = help: the trait `halogen::Boolean` is not implemented for `OrderStatus`
    = note: `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | List value and label pairs. |
| [Enum choices](#enum_options) | `enum_options` | None | Use the column enum. |
| [Boolean choices](#boolean) | `boolean` | None | Offer yes and no. |
| [Initial value](#default) | `default` | A value compatible with the column | Preselect one value. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Choose a default per user. |
| [Option descriptions](#descriptions) | `descriptions` | `(value, text)` pairs | Explain individual options. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Prevent selected choices. |
| [Choices in a row](#inline) | `inline` |  | Wrap options in a row. |
| [Option columns](#columns) | `columns` | a number, or `Responsive` | Set the grid width. |
| [Column filling order](#grid_direction) | `grid_direction` | `GridDirection` | Choose which direction fills first. |

[Field basics](field-basics.md) covers the group label. See [Validation rules](validation-rules.md) for choice errors.

## Options and values

Give the radio group one source. Each value must decode as the bound column.

### Declared choices [#options-1]

To offer delivery only, list Standard and Express with their prices. Order follows the supplied pairs. Duplicate values, incompatible types and repeated sources stop boot.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/3]{meta='preview="A Shipping method radio with two options, ‘Standard, free over $50’ and ‘Express, $12’, and Express chosen."'}

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.options)

### Enum choices [#enum_options]

Use `Radio::enum_options` to include every shipping method in declaration order. `HasLabel` supplies labels. Stored values follow serde names.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/4]{meta='preview="Standard, Express and Pickup radio options with Express selected."'}

[`enum_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.enum_options)

### Boolean choices [#boolean]

For `Order::gift_wrap`, `boolean` reads **Yes** and **No** from the request catalog's `values.true` and `values.false` keys.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/5]{meta='preview="A Gift wrap radio with Yes and No in one row, and Yes chosen for order 10263."'}

[`boolean` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.boolean)

### Initial value [#default]

`default` selects a method on Create. It also fills an omitted writable value. Edit shows the saved method.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.default)

### Initial value from the user [#default_with]

Import `User` and return a compatible value from `default_with`. Admins start with Standard and staff taking counter orders start with Pickup.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/6]{meta='title="src/admin/resources/products.rs"'}

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.default_with)

## Describing and disabling options

Give users enough information to choose and keep unavailable methods visible when the restriction matters.

### Option descriptions [#descriptions]

Add descriptions after declaring the choices. `ShippingMethod::descriptions` maps each value to supporting text. Unknown values stop boot.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/7]{meta='preview="Shipping method options with delivery descriptions, and Express selected."'}

[`descriptions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.descriptions)

### Unavailable choices [#disabled_options_with]

`disabled_options_with` receives each serialized value as `&str`. This order field disables pickup while the counter is closed. The server rejects that choice too.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/8]{meta='preview="A Shipping method radio of Standard, Express and Pickup, with Express chosen and Pickup greyed out."'}

[`disabled_options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.disabled_options_with)

## Layout

Arrange options within the width of the field.

### Choices in a row [#inline]

`inline` sets shipping methods beside each other. They wrap as the form narrows.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/9]{meta='preview="Standard, Express and Pickup radio choices in a row, with Express selected."'}

[`inline` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.inline)

### Option columns [#columns]

`OrderStatus::options` supplies the status labels. A count of two allows two columns where each can occupy at least 14 rem. Use `Responsive` for explicit container thresholds.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/10]{meta='preview="Five Status radio choices in two columns filled across, with Shipped selected."'}

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.columns)

### Column filling order [#grid_direction]

`GridDirection::Column` fills the first column before starting the second. Use `GridDirection::Row` to fill across.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/11]{meta='preview="Five Status radio choices filling down two columns, with Shipped selected."'}

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.grid_direction)

## Testing

With shipping methods on the registered order resource, this [test](../testing/forms.md) sends `"drone"` through `update_raw`. It checks for a `shipping_method` error and reloads the order to verify Standard remains selected.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/radio.rs#forms/radio/12]{meta='title="tests/orders.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
