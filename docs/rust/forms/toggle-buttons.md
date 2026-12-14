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

`ToggleButtons` shows which choices are selected by marking their buttons.

## Usage

`ProductResource` groups the status buttons below the category tree and starts on Draft. Import `HasOptions`, `HasColor` and `HasIcon` to use the mappings on `ProductStatus`.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/1]{meta='title="src/admin/resources/products.rs" preview="A product’s form ending in its status as three joined buttons, Draft, Active and Archived, with Active chosen."'}

**Binds to:** scalar or list columns, including nullable forms.

**Compiles only on:** lists for `multiple` and booleans for `boolean`. Call `tooltips` before `hidden_button_labels` to make that method available.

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
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | Set the choices in order. |
| [Boolean choices](#boolean) | `boolean` | None | Offer yes and no. |
| [Initial value](#default) | `default` | A value compatible with the column | Start with a fixed choice. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Choose a default per user. |
| [Multiple selection](#multiple) | `multiple` | None | Accept several choices. |
| [Selected colors](#colors) | `colors` | `(value, Color)` pairs | Colour selected buttons. |
| [Option icons](#icons) | `icons` | `(value, Icon)` pairs | Identify choices visually. |
| [Button descriptions](#tooltips) | `tooltips` | `(value, text)` pairs | Explain choices on focus or hover. |
| [Icon-only buttons](#hidden_button_labels) | `hidden_button_labels` |  | Show icons alone. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Block matching values. |
| [Joined buttons](#grouped) | `grouped` | None | Join adjacent buttons. |
| [Option columns](#columns) | `columns` | a number, or `Responsive` | Arrange choices in columns. |
| [Column filling order](#grid_direction) | `grid_direction` | `GridDirection` | Choose the filling direction. |
| [Button size](#size) | `size` | `ActionSize` | Set the button size. |
| [Full-width choices](#full_width) | `full_width` | None | Use the available width. |

See [Field basics](field-basics.md) for field placement and [Validation rules](validation-rules.md) for choice errors.

## Options and values

Use one option source. Values must fit the scalar or list item type. Duplicate values and a mix of boolean and other option kinds stop boot.

### Declared choices [#options-1]

In the order form, pass `OrderStatus::options()` to build one button for each status in order.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/3]{meta='preview="A Status field of five buttons, Pending, Processing, Shipped, Delivered and Cancelled, with Shipped chosen."'}

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.options)

### Boolean choices [#boolean]

For gift wrap, `boolean` offers **Yes** and **No** using the catalog's `values.true` and `values.false` keys.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/4]{meta='preview="A Gift wrap field of joined Yes and No buttons, with Yes chosen for order 10263."'}

[`boolean` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.boolean)

### Initial value [#default]

`default` preselects Draft in the product example. It also supplies an omitted writable value on Create. Edit reads the record.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.default)

### Initial value from the user [#default_with]

`default_with` takes the signed-in user and returns a value the column can decode. An incompatible result causes a server error.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.default_with)

### Multiple selection [#multiple]

Bind `Customer::newsletters` to let users choose several subscriptions. `multiple` makes the list requirement explicit. Each newsletter supplies its own icon.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/5]{meta='preview="A Newsletters field of three buttons with icons, New arrivals, Offers and Back in stock, with the first two chosen."'}

[`multiple` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.multiple)

## Look

Declare the choices before adding colours, icons and descriptions. The mappings use option values as keys.

### Selected colors [#colors]

`ProductStatus::colors` supplies the selected colours. A choice without an override uses `Color::Primary`.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/6]{meta='preview="Draft, Active and Archived status buttons with Active selected in green."'}

[`colors` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.colors)

### Option icons [#icons]

Pair `ProductStatus::icons` with the same enum's options. An icon for an unknown choice stops boot.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/7]{meta='preview="Draft, Active and Archived status buttons with pencil, circle-check and archive icons."'}

[`icons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.icons)

### Button descriptions [#tooltips]

`tooltips` gives each button an explanation on hover and keyboard focus. Use descriptions that distinguish the choices without relying on colour.

[`tooltips` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.tooltips)

### Icon-only buttons [#hidden_button_labels]

Use `Newsletter::descriptions` for tooltips before hiding the visible labels. Accessible labels remain. Boot checks that every choice has an icon and tooltip.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/8]{meta='preview="A Newsletters field of three icon-only buttons, sparkles, percent badge and package check, with the first two chosen."'}

[`hidden_button_labels` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.hidden_button_labels)

### Unavailable choices [#disabled_options_with]

Leave **Delivered** visible while reserving that transition for the carrier. The predicate receives the serialized status. A direct submission of the disabled choice also fails.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/9]{meta='preview="Five Status buttons with Shipped selected and Delivered disabled."'}

[`disabled_options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.disabled_options_with)

## Layout

Choose how to arrange the buttons within the field's space.

### Joined buttons [#grouped]

`grouped` joins the product statuses into a single segmented control.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/10]{meta='preview="Joined Draft, Active and Archived status buttons with Active selected."'}

[`grouped` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.grouped)

### Option columns [#columns]

Display order statuses in up to two columns. A numeric count leaves at least 14 rem per column. Use `Responsive` for specific container widths.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/11]{meta='preview="Five Status buttons in two columns filled across, with Shipped selected."'}

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.columns)

### Column filling order [#grid_direction]

`GridDirection::Column` fills down before moving across. `GridDirection::Row` fills across each row first.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/12]{meta='preview="Five Status buttons filling down two columns, with Shipped selected."'}

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.grid_direction)

### Button size [#size]

The default is `ActionSize::Medium`. Choose `ExtraSmall`, `Small` or `Large` to change it. This product field combines large buttons with the full row width.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/13]{meta='preview="Three large Status buttons, Draft, Active and Archived, stretched across the form, with Active chosen."'}

[`size` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.size)

### Full-width choices [#full_width]

Use `full_width` alone to stretch the product status choices at their default size.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle_buttons.rs#forms/toggle-buttons/14]{meta='preview="Draft, Active and Archived buttons stretched across the Status field, with Active selected."'}

[`full_width` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.full_width)

## Testing

This [test](../testing/forms.md) submits `OrderStatus::Processing` as staff. It checks the redirect and reloads the order to confirm the status changed.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/toggle_buttons.rs#forms/toggle-buttons/15]{meta='title="tests/orders.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
