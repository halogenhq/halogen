---
title: Toggle Buttons
description: Show each option as a button that your team can press, with its own color and icon.
type: reference
related:
  - forms/radio
  - forms/checkbox-list
  - forms/toggle
  - forms/fields
filament: ToggleButtons
api:
  rust: halogen::form::ToggleButtons
  go: halogenhq.dev/halogen/form.ToggleButtons
---

## Introduction

Toggle buttons show each option as a button, so your team can choose one with a single press. :rust[You may pass the options of an enum to the `options` method:]:go[You may pass the constants of an enum to the `EnumOptions` method:]:php[You may pass an enum column to the `ToggleButtons::enum` method:]

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-3]{meta='title="src/admin/resources/orders.rs" preview="Five Status buttons, Pending, Processing, Shipped, Delivered and Cancelled, with Shipped chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/toggle-buttons.php#forms/checkbox-list/toggle-buttons-3]{meta='title="app/Admin/OrderResource.php"'}

:::rust
`OrderStatus::options()` comes from the `HasOptions` trait, and each label comes from `HasLabel`. Derive both on your enum. If your column isn't an enum, pass value and label pairs instead, such as `[("draft", "Draft"), ("active", "Active")]`.
:::

:::go
Each label comes from the enum's `Label` method. If your column isn't an enum, pass value and label pairs to the `Options` method instead, such as `form.Option("draft", "Draft")`.
:::

:::php
By default, each label is the case's name in words, so `InReview` reads "In review". If you would like other words, implement the `HasLabel` interface on your enum. If your column isn't an enum, use `ToggleButtons::make` and pass the labels by value to the `options` method, such as `['draft' => 'Draft', 'active' => 'Active']`.
:::

Only the option's value is saved. When the form is submitted, Halogen checks that the value is one of the options.

:rust[If the column is nullable,]:go[If the column is nullable,]:php[If you call the `nullable` method,] pressing the chosen button again clears the field. Otherwise, your team can only change to another option.

Toggle buttons work best with a few short labels. For longer ones, use a [radio](radio.md) or a [select](select.md).

Like every field, toggle buttons also have methods such as :rust[`label`]:go[`Label`]:php[`label`] and :rust[`required`]:go[`Required`]:php[`required`]. You may read about them on the [fields page](fields.md).

## Boolean options

For a boolean column, the :rust[`boolean`]:go[`Boolean`]:php[`ToggleButtons::boolean`] method offers "Yes" and "No":

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-4]{meta='title="src/admin/resources/orders.rs" preview="A Gift wrap field of joined Yes and No buttons, with Yes chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/toggle-buttons.php#forms/checkbox-list/toggle-buttons-4]{meta='title="app/Admin/OrderResource.php"'}

:::rust
If you would like other words, such as "Open" and "Closed", pass `true` and `false` to the `options` method with your own labels.
:::

## Selecting multiple options

:rust[If your column stores a list, your team may press more than one button. The `multiple` method makes this clear in your code:]:go[If your column stores a list, your team may press more than one button. The `Multiple` method makes this clear in your code:]:php[If your column stores a list, call the `multiple` method to let your team press more than one button:]

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-5]{meta='title="src/admin/resources/customers.rs" preview="Three Newsletters buttons with icons, New arrivals and Offers chosen and Back in stock not."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-5]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/toggle-buttons.php#forms/checkbox-list/toggle-buttons-5]{meta='title="app/Admin/CustomerResource.php"'}

The column must be able to hold a list, such as :rust[`Json<Vec<String>>`]:go[`db.JSON[[]string]`]:php[a JSON column that your model casts with `AsEnumCollection`]. Pressing a chosen button again removes it from the list.

## Setting a default option

You may choose an option in advance on the create page using the :rust[`default`]:go[`Default`]:php[`default`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-default]{meta='title="src/admin/resources/products.rs" preview="Draft, Active and Archived buttons, with Draft chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-default]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/toggle-buttons.php#forms/checkbox-list/toggle-buttons-default]{meta='title="app/Admin/ProductResource.php"'}

If the default depends on who is creating the record, pass a function to :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`]. In this example, an admin's product starts as active:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-default-with]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-default-with]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/toggle-buttons.php#forms/checkbox-list/toggle-buttons-default-with]{meta='title="app/Admin/ProductResource.php"'}

A default is only used when creating a record. It never changes a record that already exists.

## Disabling options

Sometimes you want to show an option without letting anyone choose it. You may do this using the :rust[`disabled_options_with`]:go[`DisabledOptionsFunc`]:php[`disabledOptions`] method, and the server refuses the option too. In this example, only the carrier marks an order as delivered:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-9]{meta='title="src/admin/resources/orders.rs" preview="Five Status buttons with Shipped chosen and Delivered faded, since it is disabled."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-9]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/toggle-buttons.php#forms/checkbox-list/toggle-buttons-9]{meta='title="app/Admin/OrderResource.php"'}

:::rust
Your function receives each value as text. It doesn't receive the user or the request, so it should always give the same answer for the same value.
:::

:::go
Your function receives each value as text. It doesn't receive the user or the request, so it should always give the same answer for the same value.
:::

:::php
If the answer depends on the user, pass a function to `disabledOptionsUsing` instead. It receives each value as text and runs for each request.
:::

## Customizing the buttons

### Changing the colors

By default, the chosen button uses your panel's primary color. You may give each option a color of its own using the :rust[`colors`]:go[`Colors`]:php[`colors`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-6]{meta='title="src/admin/resources/products.rs" preview="Draft, Active and Archived buttons, with Active chosen in green."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/toggle-buttons.php#forms/checkbox-list/toggle-buttons-6]{meta='title="app/Admin/ProductResource.php"'}

:::go
If your enum has a `Color` method, pass its constants to `EnumColors` instead, as in `EnumColors(models.ProductStatuses...)`. The `EnumIcons` method below reads `Icon` in the same way.
:::

:::php
If your enum implements the `HasColor` interface, the buttons use its colors by themselves. In the same way, they use the icons of an enum that implements `HasIcon`.
:::

A button only shows its color while it is chosen.

### Adding icons

You may show an icon before each label using the :rust[`icons`]:go[`Icons`]:php[`icons`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-7]{meta='title="src/admin/resources/products.rs" preview="Draft, Active and Archived buttons, each with an icon before its label."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-7]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/toggle-buttons.php#forms/checkbox-list/toggle-buttons-7]{meta='title="app/Admin/ProductResource.php"'}

### Showing only the icons

If space is tight, you may hide the labels using the :rust[`hidden_button_labels`]:go[`HiddenButtonLabels`]:php[`hiddenButtonLabels`] method. Every option then needs an icon, and a tooltip that you set with the :rust[`tooltips`]:go[`Tooltips`]:php[`tooltips`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-8]{meta='title="src/admin/resources/customers.rs" preview="Three Newsletters buttons that show icons alone, with the first two chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-8]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/toggle-buttons.php#forms/checkbox-list/toggle-buttons-8]{meta='title="app/Admin/CustomerResource.php"'}

The tooltip appears when someone points at a button. Screen readers still announce the label.

:::rust
Call `tooltips` before `hidden_button_labels`. The code doesn't compile without it. If an option has no icon or tooltip, the panel doesn't start.
:::

:::go
If an option has no icon or tooltip, the panel doesn't start.
:::

:::php
If an option has no icon or tooltip, the panel doesn't start.
:::

You may also use tooltips on buttons that keep their labels.

### Changing the size

By default, the buttons are medium, like the other fields of a form. You may make them larger or smaller using the :rust[`size`]:go[`Size`]:php[`size`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-13]{meta='title="src/admin/resources/products.rs" preview="Three large Status buttons with Active chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-13]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/toggle-buttons.php#forms/checkbox-list/toggle-buttons-13]{meta='title="app/Admin/ProductResource.php"'}

## Arranging the buttons

### Joining the buttons

By default, there is a gap between the buttons. You may join them into one control using the :rust[`grouped`]:go[`Grouped`]:php[`grouped`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-10]{meta='title="src/admin/resources/products.rs" preview="Draft, Active and Archived joined into one control, with Active chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-10]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/toggle-buttons.php#forms/checkbox-list/toggle-buttons-10]{meta='title="app/Admin/ProductResource.php"'}

On a phone, the joined buttons fill the width of the field. If the form is too narrow for all of them in one row, the buttons separate and continue on the next row. Buttons in [columns](#showing-the-buttons-in-columns) are never joined.

### Filling the width of the form

You may stretch the buttons across the field using the :rust[`full_width`]:go[`FullWidth`]:php[`fullWidth`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-14]{meta='title="src/admin/resources/products.rs" preview="Draft, Active and Archived sharing the full width of the field, with Active chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-14]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/toggle-buttons.php#forms/checkbox-list/toggle-buttons-14]{meta='title="app/Admin/ProductResource.php"'}

### Showing the buttons in columns

For a longer list, you may line the buttons up in columns using the :rust[`columns`]:go[`Columns`]:php[`columns`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-11]{meta='title="src/admin/resources/orders.rs" preview="Five Status buttons in two columns that fill row by row, with Shipped chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-11]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/toggle-buttons.php#forms/checkbox-list/toggle-buttons-11]{meta='title="app/Admin/OrderResource.php"'}

:rust[To change the number of columns with the width of the form, pass a `Responsive` value, as you may for a [checkbox list](checkbox-list.md#responsive-columns).]:go[To change the number of columns with the width of the form, use the `ResponsiveColumns` method, as you may for a [checkbox list](checkbox-list.md#responsive-columns).]:php[To change the number of columns with the width of the form, pass an array, as you may for a [checkbox list](checkbox-list.md#responsive-columns).]

By default, the buttons fill each row from the start. You may fill the first column before the second using the :rust[`grid_direction`]:go[`GridDirection`]:php[`gridDirection`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/toggle_buttons.rs#forms/checkbox-list/toggle-buttons-12]{meta='title="src/admin/resources/orders.rs" preview="Five Status buttons in two columns that fill from top to bottom, with Shipped chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/toggle-buttons/admin/products.go#forms/checkbox-list/toggle-buttons-12]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/toggle-buttons.php#forms/checkbox-list/toggle-buttons-12]{meta='title="app/Admin/OrderResource.php"'}

## Available methods

This table lists every method on this page. Toggle buttons also have the [methods that all fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Choices | `options` | `Options`, `EnumOptions` | `options`, `ToggleButtons::enum` | Supply value and label pairs or enum choices. |
| Yes and no | `boolean` | `Boolean` | `ToggleButtons::boolean` | Offer both states of a boolean. |
| List column | `multiple` | `Multiple` | `multiple` | Declare that several buttons can be chosen. |
| Starting option | `default`, `default_with` | `Default`, `DefaultFunc` | `default`, `defaultUsing` | Choose an option in advance on the create page. |
| Unavailable choices | `disabled_options_with` | `DisabledOptionsFunc` | `disabledOptions`, `disabledOptionsUsing` | Show options that nobody can choose or save. |
| Appearance | `colors`, `icons` | `Colors`, `EnumColors`, `Icons`, `EnumIcons` | `colors`, `icons` | Give each option a color or an icon. |
| Icons alone | `tooltips`, `hidden_button_labels` | `Tooltips`, `HiddenButtonLabels` | `tooltips`, `hiddenButtonLabels` | Explain each button and hide its label. |
| Size | `size`, `full_width` | `Size`, `FullWidth` | `size`, `fullWidth` | Resize the buttons or stretch them across the field. |
| Joined buttons | `grouped` | `Grouped` | `grouped` | Join the buttons into one control. |
| Columns | `columns` | `Columns`, `ResponsiveColumns` | `columns` | Line the buttons up in columns. |
| Fill direction | `grid_direction` | `GridDirection` | `gridDirection` | Fill the columns across or down. |
