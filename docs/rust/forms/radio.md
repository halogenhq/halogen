---
title: Radio
description: Radio shows every option of a single choice as a radio button, with descriptions, disabled options and a row or columns layout.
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

`Radio` is a field that shows every option at once and lets the user choose one.

## Usage

In `OrderResource`, the shipping method starts at `ShippingMethod::Standard` on the Create page. `enum_options` lists the methods, and `descriptions` puts each one's delivery time below its label, which `HasDescription` gives.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form ending in three shipping methods, Standard, Express and Pickup, each with its delivery time, and Express chosen."'}

**Binds to:** a column of text, a number, an enum or a `bool` that a form writes and that serializes, or an `Option` of one. For several values, use a [`CheckboxList`](checkbox-list.md). A list column panics as the panel boots with “the `newsletters` radio chooses one value, but its column holds a list: use a multiple select”.

**Compiles only on:** a `bool` column for `boolean`, and a type that implements `HasOptions` for `enum_options`.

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
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | Adds options in the order given. |
| [Enum choices](#enum_options) | `enum_options` | Nothing | Adds each value of the column's enum, labelled by `HasLabel`. |
| [Boolean choices](#boolean) | `boolean` | Nothing | Offers **Yes** and **No** on a `bool` column. |
| [Default](#default) | `default` | A value of the column | Starts the Create page with that option chosen. |
| [Default for the user](#default_with) | `default_with` | `Fn(&User) -> V` | Works the chosen option out for the user. |
| [Option descriptions](#descriptions) | `descriptions` | `(value, text)` pairs, the text as words or a catalog key | Puts a line of text under the labels of those options. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Shows matching options disabled and refuses them. |
| [Choices in a row](#inline) | `inline` | Nothing | Lays the options out side by side. |
| [Option columns](#columns) | `columns` | A number or a `Responsive` | Lays the options out in columns. |
| [Column filling order](#grid_direction) | `grid_direction` | `GridDirection` | Fills the columns across or down. |

[Field basics](field-basics.md) covers the options that every field shares, such as `label`, `helper_text` and `required`. [Validation rules](validation-rules.md#lists-and-choices) lists the messages of a refused choice.

## Options and values

A radio's options come from `options` and `enum_options`, which each add to the list, or from `boolean` alone. An option's label is what the user reads, words or a [catalog's key](../../panels/languages.md#label-your-own-fields-from-a-catalog) in the request's locale. Its value is what the column decodes. The server refuses a value outside the options.

A radio that names no source of options has no value that a save could choose, so the panel fails to boot. An `options` call over an empty list boots, and a save then chooses no value.

```text
OrderResource: `shipping_method` names no source of options: give it one with `options`, `enum_options` or `boolean`
```

### Declared choices [#options-1]

`options` takes `(value, label)` pairs, shown in the order given, after the options of an earlier call. A value serializes to a string, a number or a boolean that the column takes. To offer delivery alone, list Standard and Express with their prices.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/3]{meta='preview="A Shipping method radio with two options, ‘Standard, free over $50’ and ‘Express, $12’, and Express chosen."'}

The panel fails to boot on a value that two options share, in one call or two, a value that the column can't take, booleans mixed with other values, and options beside `boolean`.

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.options)

### Enum choices [#enum_options]

`enum_options` adds every shipping method in the enum's declaration order, its values from `HasOptions` and their labels from `HasLabel`. The form writes each value's serde name, such as `express`, which stays the same when its label changes.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/4]{meta='preview="Standard, Express and Pickup radio options with Express selected."'}

[`enum_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.enum_options)

### Boolean choices [#boolean]

`boolean` offers **Yes** and **No** on a `bool` column, the catalog's `values.true` and `values.false` in the request's locale, and takes no other options. For labels of your own, write `options([(true, "Open"), (false, "Closed")])`. This gift wrap choice shows both in a row.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/5]{meta='preview="A Gift wrap radio with Yes and No in one row, and Yes chosen for order 10263."'}

[`boolean` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.boolean)

### Default [#default]

`default` chooses an option on the Create page, and a create that leaves the field out writes it. The Edit page shows the stored choice. The [usage](#usage) sample starts at `ShippingMethod::Standard`. A value that the column can't take panics as the panel boots. One that the radio doesn't offer, or that it disables, fails the boot.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.default)

### Default for the user [#default_with]

`default_with` takes a closure over the user who opens the Create page, which returns a value of the column, and a create that leaves the field out writes it too. Import `User`. An admin starts with Standard, and the staff who take orders at the counter start with Pickup. A value that the column can't take is a server error when the page opens. A create checks the value against the options.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/6]{meta='title="src/admin/resources/orders.rs"'}

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.default_with)

## Describing and disabling options

A description helps the user choose. A disabled option stays in sight, and the server refuses it.

### Option descriptions [#descriptions]

`descriptions` puts a line of text under the label of each option that it names. `ShippingMethod::descriptions()`, from `#[derive(HasDescription)]`, gives each method its delivery time. The call may come before or after the options. A value that no option holds fails the boot:

```text
OrderResource: `shipping_method` gives a description to `drone`, which none of its options holds: add the option, or drop the value
```

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/7]{meta='preview="Shipping method options with delivery descriptions, and Express selected."'}

[`descriptions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.descriptions)

### Unavailable choices [#disabled_options_with]

`disabled_options_with` takes each option's value as a `&str`, `"true"` and `"false"` for a boolean radio, and disables the options that it holds for. This order field disables pickup while the counter is closed, and the server refuses that value too.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/8]{meta='preview="A Shipping method radio of Standard, Express and Pickup, with Express chosen and Pickup greyed out."'}

[`disabled_options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.disabled_options_with)

## Layout

The options stack by default. A row suits short labels, and columns leave room for descriptions.

### Choices in a row [#inline]

`inline` puts the shipping methods beside each other, and they wrap as the form narrows. A row ignores `columns`.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/9]{meta='preview="Standard, Express and Pickup radio choices in a row, with Express selected."'}

[`inline` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.inline)

### Option columns [#columns]

`columns` takes a number or a `Responsive`. A number lays the options out in as many of its columns as the container fits at 14rem each. A `Responsive`, such as `Responsive::new(1).from(ContainerSize::Md, 3)`, sets the count from each [container size](../layouts/grid-and-flex.md#container-sizes) up, and below the first, the options stack. `OrderStatus::options()` gives the five statuses, here in two columns.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/10]{meta='preview="Five Status radio choices in two columns filled across, with Shipped selected."'}

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.columns)

### Column filling order [#grid_direction]

The options fill the columns across, row by row. `GridDirection::Column` fills the first column before the second.

::include[../../../rust/examples/shop/docs/forms-fields/src/radio.rs#forms/radio/11]{meta='preview="Five Status radio choices filling down two columns, with Shipped selected."'}

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.grid_direction)

## Testing

This [test](../testing/forms.md) runs on Shop's registered `OrderResource`, whose form has the shipping methods. As one of the staff, it sends `"drone"` through `update_raw`, checks the error on `shipping_method`, and reloads the order to find Standard still stored.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/radio.rs#forms/radio/12]{meta='title="tests/orders.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Reference: [CheckboxList](checkbox-list.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
