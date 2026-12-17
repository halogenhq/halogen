---
title: ToggleButtons
description: ToggleButtons presents single or multiple choices as buttons with selected states.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: ToggleButtons
---

`ToggleButtons` shows each choice as a button, and marks the chosen ones.

## Usage

`ProductResource` joins the status buttons below the category tree, and starts on Draft. Import `HasOptions`, `HasColor` and `HasIcon` for the mappings of `ProductStatus`.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/1]{meta='title="src/admin/resources/products.rs" preview="A product’s form ending in its status as three joined buttons, Draft, Active and Archived, with Active chosen."'}

**Binds to:** a scalar or a list column, nullable or not.

**Compiles only on:** a list column for `multiple`, and a `bool` column for `boolean`. `hidden_button_labels` exists once `tooltips` has been called:

<details>
<summary>Compiler rejection</summary>

```text
error[E0599]: no method named `hidden_button_labels` found for struct `halogen::form::ToggleButtons<Order, OrderStatus>` in the current scope
 --> src/admin/resources/orders.rs:7:75
  |
7 |         ToggleButtons::new(Order::status).options(OrderStatus::options()).hidden_button_labels(),
  |         ---------------------------------                                 ^^^^^^^^^^^^^^^^^^^^ private field, not a method
  |         |
  |         method `hidden_button_labels` is available on `halogen::form::ToggleButtons<Order, OrderStatus>`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | Sets the choices in order. |
| [Boolean choices](#boolean) | `boolean` | Nothing | Offers yes and no. |
| [Initial value](#default) | `default` | A value of the column | Starts with a choice. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V` | Starts with the user's choice. |
| [Multiple selection](#multiple) | `multiple` | Nothing | Allows several choices. |
| [Selected colors](#colors) | `colors` | `(value, Color)` pairs | Colours the chosen buttons. |
| [Option icons](#icons) | `icons` | `(value, Icon)` pairs | Marks each choice with an icon. |
| [Button descriptions](#tooltips) | `tooltips` | `(value, text)` pairs | Explains choices on focus or hover. |
| [Icon-only buttons](#hidden_button_labels) | `hidden_button_labels` | Nothing | Shows the icons alone. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Refuses some choices. |
| [Joined buttons](#grouped) | `grouped` | Nothing | Joins the buttons into one control. |
| [Option columns](#columns) | `columns` | A number or `Responsive` | Lays the choices out in columns. |
| [Column filling order](#grid_direction) | `grid_direction` | `GridDirection` | Fills across or down. |
| [Button size](#size) | `size` | `ActionSize` | Sizes the buttons. |
| [Full-width choices](#full_width) | `full_width` | Nothing | Stretches the buttons across the field. |

[Field basics](field-basics.md) covers the field's placement, and [Validation rules](validation-rules.md) the errors of a choice.

## Options and values

Toggle buttons have one source of options, and each value fits the column's type, or its items' type on a list. A repeated value, and booleans mixed with other values, stop the boot.

### Declared choices [#options-1]

The order form passes `OrderStatus::options()` for one button per status, in order.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/3]{meta='preview="A Status field of five buttons, Pending, Processing, Shipped, Delivered and Cancelled, with Shipped chosen."'}

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.options)

### Boolean choices [#boolean]

On gift wrap, `boolean` offers **Yes** and **No** from the catalog's `values.true` and `values.false`.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/4]{meta='preview="A Gift wrap field of joined Yes and No buttons, with Yes chosen for order 10263."'}

[`boolean` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.boolean)

### Initial value [#default]

`default` chooses Draft in the product example, and a create that leaves the field out writes it. The Edit page reads the record.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.default)

### Initial value from the user [#default_with]

`default_with` takes the signed-in user and returns a value of the column. A value that the column can't take is a server error when the page opens.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.default_with)

### Multiple selection [#multiple]

On `Customer::newsletters`, the user chooses several subscriptions, each with its own icon. `multiple` states that the column is a list.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/5]{meta='preview="A Newsletters field of three buttons with icons, New arrivals, Offers and Back in stock, with the first two chosen."'}

[`multiple` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.multiple)

## Look

`colors`, `icons` and `tooltips` name options by value, before or after the options themselves. A value that no option holds stops the boot:

```text
ProductResource: `status` gives an icon to `retired`, which none of its options holds: add the option, or drop the value
```

### Selected colors [#colors]

`ProductStatus::colors` colours the chosen button. A choice without a colour of its own uses `Color::Primary`.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/6]{meta='preview="Draft, Active and Archived status buttons with Active selected in green."'}

[`colors` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.colors)

### Option icons [#icons]

`ProductStatus::icons` gives each status of the same enum its icon.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/7]{meta='preview="Draft, Active and Archived status buttons with pencil, circle-check and archive icons."'}

[`icons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.icons)

### Button descriptions [#tooltips]

`tooltips` explains each button on hover and on keyboard focus. Write text that tells the choices apart without their colour.

[`tooltips` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.tooltips)

### Icon-only buttons [#hidden_button_labels]

`hidden_button_labels` shows each button's icon alone, which its tooltip explains, and a screen reader still reads its label. Here `Newsletter::descriptions` gives the tooltips. An option without an icon or a tooltip stops the boot:

```text
CustomerResource: `newsletters` hides its buttons' labels, and its option `back_in_stock` has no icon or no tooltip to show instead: give it both with `icons` and `tooltips`
```

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/8]{meta='preview="A Newsletters field of three icon-only buttons, sparkles, percent badge and package check, with the first two chosen."'}

[`hidden_button_labels` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.hidden_button_labels)

### Unavailable choices [#disabled_options_with]

**Delivered** stays in sight, kept for the carrier. The predicate receives the status's value, and a request that sends the disabled choice fails too.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/9]{meta='preview="Five Status buttons with Shipped selected and Delivered disabled."'}

[`disabled_options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.disabled_options_with)

## Layout

These options arrange the buttons within the field.

### Joined buttons [#grouped]

`grouped` joins the product's statuses into one segmented control.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/10]{meta='preview="Joined Draft, Active and Archived status buttons with Active selected."'}

[`grouped` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.grouped)

### Option columns [#columns]

The order's statuses sit in up to two columns. A number keeps at least 14rem per column, and `Responsive` sets the container's widths.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/11]{meta='preview="Five Status buttons in two columns filled across, with Shipped selected."'}

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.columns)

### Column filling order [#grid_direction]

`GridDirection::Column` fills down before across, and `GridDirection::Row` fills each row first.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/12]{meta='preview="Five Status buttons filling down two columns, with Shipped selected."'}

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.grid_direction)

### Button size [#size]

The buttons are `ActionSize::Medium`, and `ExtraSmall`, `Small` or `Large` change them. This product field has large buttons across the whole row.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/13]{meta='preview="Three large Status buttons, Draft, Active and Archived, stretched across the form, with Active chosen."'}

[`size` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.size)

### Full-width choices [#full_width]

`full_width` alone stretches the product's statuses at their own size.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/14]{meta='preview="Draft, Active and Archived buttons stretched across the Status field, with Active selected."'}

[`full_width` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.full_width)

## Testing

This [test](../testing/forms.md) submits `OrderStatus::Processing` as the staff. It checks the redirect, and reloads the order to see its status changed.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/toggle_buttons.rs#forms/toggle-buttons/15]{meta='title="tests/orders.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
