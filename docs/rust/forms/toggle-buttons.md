---
title: ToggleButtons
description: Offer one or several choices as buttons, with colors for the chosen ones, icons, tooltips and a joined or grid layout.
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

`ToggleButtons` shows each choice of a field as a button, and marks the chosen ones.

## Usage

`ProductResource` ends its form with the product's status as joined buttons, which start on Draft. `HasOptions`, `HasColor` and `HasIcon` bring the `options`, `colors` and `icons` of `ProductStatus` into scope.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/1]{meta='title="src/admin/resources/products.rs" preview="A product’s form ending in its status as three joined buttons, Draft, Active and Archived, with Active chosen."'}

**Binds to:** a column of one value or a list column, nullable or not.

**Compiles only on:** a list column for `multiple`, and a `bool` column for `boolean`. `hidden_button_labels` is a method of the `ToggleButtons<M, V, Tipped>` that `tooltips` returns, so it compiles only after `tooltips`. Before it, the call fails with `E0599`, no method named `hidden_button_labels`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | Adds choices, in order. |
| [Boolean choices](#boolean) | `boolean` | Nothing | Offers Yes and No. |
| [Initial value](#default) | `default` | A value of the column | Starts a create on a choice. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V` | Starts a create on the user's choice. |
| [Multiple selection](#multiple) | `multiple` | Nothing | States that the user chooses several. |
| [Selected colors](#colors) | `colors` | `(value, Color)` pairs | Colors the chosen buttons. |
| [Option icons](#icons) | `icons` | `(value, Icon)` pairs | Marks each choice with an icon. |
| [Button descriptions](#tooltips) | `tooltips` | `(value, impl Into<Label>)` pairs | Explains a choice on hover and focus. |
| [Icon-only buttons](#hidden_button_labels) | `hidden_button_labels` | Nothing | Shows the icons alone. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Shows some choices and refuses them. |
| [Joined buttons](#grouped) | `grouped` | Nothing | Joins the buttons into one control. |
| [Option columns](#columns) | `columns` | A number or a `Responsive` | Lays the choices out in columns. |
| [Column filling order](#grid_direction) | `grid_direction` | `GridDirection` | Fills the columns across or down. |
| [Button size](#size) | `size` | `ActionSize` | Sizes the buttons. |
| [Full-width choices](#full_width) | `full_width` | Nothing | Stretches the buttons across the field. |

[Field basics](field-basics.md) covers the label, access and placement that every field shares, and [Validation rules](validation-rules.md) the message of a refused choice.

## Options and values

The buttons' choices come from `options`, each call adding to the list, or from `boolean` alone. Each value fits the column's type, or its items' type on a list column, and each button sends its value when chosen. The server accepts only the values of the options, less the disabled ones.

Buttons that name no source of options have no value that a save could choose, so the panel fails to boot. An `options` call over an empty list boots, and a save then chooses no value.

```text
ProductResource: `status` names no source of options: give it one with `options` or `boolean`
```

### Declared choices [#options-1]

`options` takes `(value, label)` pairs, such as an enum's `options()`, and adds them after the options of an earlier call. A label is words or a catalog's key, read in the request's locale. A value serializes to a string, a number or a boolean. Here each order status gets a button, in order.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/3]{meta='preview="A Status field of five buttons, Pending, Processing, Shipped, Delivered and Cancelled, with Shipped chosen."'}

Each of these panics, so that the panel fails to boot:

- a value that the column can't take;
- a value that two options share, in one call or two;
- booleans mixed with other values;
- options beside `boolean`.

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.options)

### Boolean choices [#boolean]

`boolean` offers `true` and `false` on a `bool` column, labelled from the catalog's `values.true` and `values.false`, **Yes** and **No** in English. It takes no other options, and a call after `options` panics. For other labels, pass `options([(true, "Open"), (false, "Closed")])`.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/4]{meta='preview="A Gift wrap field of joined Yes and No buttons, with Yes chosen for order 10263."'}

[`boolean` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.boolean)

### Initial value [#default]

`default` starts the Create page on a choice, Draft in the product's form, and a create writes it when the input leaves the field out. On a list column it takes a list. The Edit page shows the record's value. A default that the column can't take panics, so that the panel fails to boot. One that no button holds, or whose button is disabled, fails the boot too.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.default)

### Initial value from the user [#default_with]

`default_with` takes the signed-in user and returns a value of the column, which a create also writes when the input leaves the field out. A value that the column can't take is a server error when the page opens. A create checks the value against the options.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.default_with)

### Multiple selection [#multiple]

On a list column, such as `Customer::newsletters`, the buttons choose several values, here each subscription with its icon. Toggle buttons on a list column always choose several. `multiple` states it where the form is read, and compiles on a list column alone.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/5]{meta='preview="A Newsletters field of three buttons with icons, New arrivals, Offers and Back in stock, with the first two chosen."'}

[`multiple` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.multiple)

## Look

`colors`, `icons` and `tooltips` name options by value, before or after `options`. A value that no option holds fails the boot:

```text
ProductResource: `status` gives an icon to `retired`, which none of its options holds: add the option, or drop the value
```

### Selected colors [#colors]

`ProductStatus::colors` colors each chosen button by its status: gray for Draft, success for Active and warning for Archived. A choice without a color of its own is `Color::Primary`.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/6]{meta='preview="Draft, Active and Archived status buttons with Active selected in green."'}

[`colors` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.colors)

### Option icons [#icons]

`ProductStatus::icons` gives each status its icon: a pencil, a circle with a check and an archive box.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/7]{meta='preview="Draft, Active and Archived status buttons with pencil, circle-check and archive icons."'}

[`icons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.icons)

### Button descriptions [#tooltips]

`tooltips` explains each button on hover and on keyboard focus, without changing the choice. A text is words or a catalog's key. Write text that tells the choices apart without their color.

[`tooltips` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.tooltips)

### Icon-only buttons [#hidden_button_labels]

`hidden_button_labels` shows each button's icon alone, which its tooltip explains, and a screen reader still reads its label. Here `Newsletter::descriptions` gives the tooltips. An option without an icon or a tooltip fails the boot:

```text
CustomerResource: `newsletters` hides its buttons' labels, and its option `back_in_stock` has no icon or no tooltip to show instead: give it both with `icons` and `tooltips`
```

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/8]{meta='preview="A Newsletters field of three icon-only buttons, sparkles, percent badge and package check, with the first two chosen."'}

[`hidden_button_labels` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.hidden_button_labels)

### Unavailable choices [#disabled_options_with]

The carrier's tracking marks an order delivered, so **Delivered** stays in sight and no one on the team can press it. The predicate receives each option's value as text, and the server refuses a request that sends a disabled value.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/9]{meta='preview="Five Status buttons with Shipped selected and Delivered disabled."'}

[`disabled_options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.disabled_options_with)

## Layout

The buttons sit in a row that wraps, unless these options join them or lay them out in a grid.

### Joined buttons [#grouped]

`grouped` joins the product's statuses into one segmented control. It suits a few short choices.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/10]{meta='preview="Joined Draft, Active and Archived status buttons with Active selected."'}

[`grouped` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.grouped)

### Option columns [#columns]

The order's statuses sit in up to two columns. A number shows as many of them as the container fits at 14rem each. A `Responsive`, such as `Responsive::new(1).from(ContainerSize::Md, 4)`, sets the count for each [container size](../layouts/grid-and-flex.md#container-sizes).

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/11]{meta='preview="Five Status buttons in two columns filled across, with Shipped selected."'}

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.columns)

### Column filling order [#grid_direction]

The columns fill across, row by row, unless `GridDirection::Column` fills each column down first.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/12]{meta='preview="Five Status buttons filling down two columns, with Shipped selected."'}

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.grid_direction)

### Button size [#size]

The buttons are `ActionSize::Medium`, as a form's other controls are, and `ExtraSmall`, `Small` or `Large` change them. This product field has large buttons across the whole field, which suit a touch screen.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/13]{meta='preview="Three large Status buttons, Draft, Active and Archived, stretched across the form, with Active chosen."'}

[`size` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.size)

### Full-width choices [#full_width]

`full_width` stretches the product's statuses across the field, at their own size.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/14]{meta='preview="Draft, Active and Archived buttons stretched across the Status field, with Active selected."'}

[`full_width` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.full_width)

## Testing

This [test](../testing/forms.md) submits `OrderStatus::Processing` as a member of staff, checks the redirect to the Edit page, and reads the order again to see its status.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/toggle_buttons.rs#forms/toggle-buttons/15]{meta='title="tests/orders.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
