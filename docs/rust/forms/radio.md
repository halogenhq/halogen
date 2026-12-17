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

`Radio` keeps every choice in sight and lets the user pick one.

## Usage

In `OrderResource`, the shipping method starts at `ShippingMethod::Standard`. Import `HasDescription` to put each method's description below its label.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form ending in three shipping methods, Standard, Express and Pickup, each with its delivery time, and Express chosen."'}

**Binds to:** text, numbers, enums and booleans, nullable or not.

**Compiles only on:** a boolean column for `boolean`, and a `HasOptions` type for `enum_options`. A list column stops the boot with “the `newsletters` radio chooses one value, but its column holds a list: use a multiple select”.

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
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | Lists the choices. |
| [Enum choices](#enum_options) | `enum_options` | Nothing | Lists the column's enum. |
| [Boolean choices](#boolean) | `boolean` | Nothing | Offers yes and no. |
| [Initial value](#default) | `default` | A value of the column | Starts with a choice. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V` | Starts with the user's choice. |
| [Option descriptions](#descriptions) | `descriptions` | `(value, text)` pairs | Explains options. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Refuses some choices. |
| [Choices in a row](#inline) | `inline` | Nothing | Lays the options out in a row. |
| [Option columns](#columns) | `columns` | A number or `Responsive` | Sets the grid's columns. |
| [Column filling order](#grid_direction) | `grid_direction` | `GridDirection` | Fills across or down. |

[Field basics](field-basics.md) covers the group's label, and [Validation rules](validation-rules.md) the errors of a choice.

## Options and values

A radio has one source of options, and each value decodes as the column's type.

### Declared choices [#options-1]

To offer delivery alone, list Standard and Express with their prices, in the order they show. A repeated value, a value that the column can't take and a second source stop the boot.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/3]{meta='preview="A Shipping method radio with two options, ‘Standard, free over $50’ and ‘Express, $12’, and Express chosen."'}

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.options)

### Enum choices [#enum_options]

`Radio::enum_options` lists every shipping method in the enum's declaration order, labelled by its `HasLabel`. The form writes each value's serde name.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/4]{meta='preview="Standard, Express and Pickup radio options with Express selected."'}

[`enum_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.enum_options)

### Boolean choices [#boolean]

On `Order::gift_wrap`, `boolean` reads **Yes** and **No** from the catalog's `values.true` and `values.false` in the request's locale.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/5]{meta='preview="A Gift wrap radio with Yes and No in one row, and Yes chosen for order 10263."'}

[`boolean` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.boolean)

### Initial value [#default]

`default` chooses a method on the Create page, and a create that leaves the field out writes it. The Edit page shows the saved method.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.default)

### Initial value from the user [#default_with]

Import `User`, and return a value of the column from `default_with`. An admin starts with Standard, and the staff who take orders at the counter with Pickup.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/6]{meta='title="src/admin/resources/products.rs"'}

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.default_with)

## Describing and disabling options

A description helps the user choose, and a disabled option stays in sight where knowing it exists matters.

### Option descriptions [#descriptions]

`ShippingMethod::descriptions` gives each method's value its text, before or after the options. A value that no option holds stops the boot:

```text
OrderResource: `shipping_method` gives a description to `drone`, which none of its options holds: add the option, or drop the value
```

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/7]{meta='preview="Shipping method options with delivery descriptions, and Express selected."'}

[`descriptions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.descriptions)

### Unavailable choices [#disabled_options_with]

`disabled_options_with` receives each option's value as a `&str`. This order field disables pickup while the counter is closed, and the server refuses that choice too.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/8]{meta='preview="A Shipping method radio of Standard, Express and Pickup, with Express chosen and Pickup greyed out."'}

[`disabled_options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.disabled_options_with)

## Layout

These options arrange the choices within the field's width.

### Choices in a row [#inline]

`inline` puts the shipping methods beside each other, and they wrap as the form narrows.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/9]{meta='preview="Standard, Express and Pickup radio choices in a row, with Express selected."'}

[`inline` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.inline)

### Option columns [#columns]

`OrderStatus::options` gives the status labels. A count of two allows two columns where each keeps at least 14rem, and `Responsive` sets the container's thresholds.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/10]{meta='preview="Five Status radio choices in two columns filled across, with Shipped selected."'}

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.columns)

### Column filling order [#grid_direction]

`GridDirection::Column` fills the first column before the second, and `GridDirection::Row` fills across.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/11]{meta='preview="Five Status radio choices filling down two columns, with Shipped selected."'}

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.grid_direction)

## Testing

With the shipping methods on the registered order resource, this [test](../testing/forms.md) sends `"drone"` through `update_raw`. It checks the `shipping_method` error, and reloads the order to see Standard still chosen.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/radio.rs#forms/radio/12]{meta='title="tests/orders.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
