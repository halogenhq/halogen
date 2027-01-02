---
title: Radio
description: Let your team choose one option from a short list that is always in view.
---

## Introduction

A radio shows every option at once and lets your team choose one. You may pass the options to the :rust[`options`]:go[`Options`]:php[`options`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-3]{meta='title="src/admin/resources/orders.rs" preview="A Shipping method radio offering Standard, free over $50, and Express, $12, which is chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/resource.go#forms/checkbox-list/radio-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Forms/Radio/OrderResource.php#forms/checkbox-list/radio-3]{meta='title="app/Admin/OrderResource.php"'}

Each option has a value and a label. Your team sees the label, and only the value is saved. When the form is submitted, the server checks that the value is one of the options.

A radio suits a few options. If you have many, a [select](select.md) takes less space. If your column holds a list, use a [checkbox list](checkbox-list.md).

Once someone has chosen an option, they can change it to another one but can't clear it. If your team should be able to clear the field, use a select or [toggle buttons](toggle-buttons.md).

Like every field, a radio also has methods such as :rust[`label`]:go[`Label`]:php[`label`] and :rust[`required`]:go[`Required`]:php[`required`]. You may read about them on the [fields page](fields.md).

## Defining options

### Using an enum

If your column is an enum, you don't need to write the labels again. :rust[The `enum_options` method offers every variant with its label:]:go[Pass the constants to the `EnumOptions` method, which reads the label of each one:]:php[The `Radio::enum` method offers every case with its label:]

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-4]{meta='title="src/admin/resources/orders.rs" preview="A Shipping method radio offering Standard, Express, which is chosen, and Pickup."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/radio.php#forms/checkbox-list/radio-4]{meta='title="app/Admin/OrderResource.php"'}

The options appear in the order :rust[of the variants in your enum]:go[you pass the constants]:php[of the cases in your enum]. The [enums page](../resources/enums.md) shows how to write the labels.

### Boolean options

For a boolean column, the :rust[`boolean`]:go[`Boolean`]:php[`Radio::boolean`] method offers "Yes" and "No":

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-5]{meta='title="src/admin/resources/orders.rs" preview="A Gift wrap radio with Yes, which is chosen, and No in one row."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/radio.php#forms/checkbox-list/radio-5]{meta='title="app/Admin/OrderResource.php"'}

:::rust
For other words, such as "Open" and "Closed", pass `true` and `false` to the `options` method with your own labels.
:::

### Options that depend on another field

Sometimes the options depend on another field. You may load them using the :rust[`options_with`]:go[`OptionsFunc`]:php[`optionsUsing`] method. In this example, only orders that ship to the United States may be picked up:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-dependent]{meta='title="src/admin/resources/orders.rs" preview="An order to the United States, with Standard, Express and Pickup under Shipping method, and Express chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-dependent]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/radio.php#forms/checkbox-list/radio-dependent]{meta='title="app/Admin/OrderResource.php"'}

Until the user chooses a country, the radio asks them to choose one. When they change the country, Halogen loads the options again and clears the choice if it isn't among them. When the form is saved, the server checks the choice against the options for that country.

You may also depend on [several fields](conditional-fields.md#dependent-options), or on a field of the [form around an item](select.md#depending-on-the-form-around-an-item) of a repeater.

## Setting a default option

You may choose an option in advance on the create page using the :rust[`default`]:go[`Default`]:php[`default`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-default]{meta='title="src/admin/resources/orders.rs" preview="A Shipping method radio with Standard chosen, above Express and Pickup."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-default]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/radio.php#forms/checkbox-list/radio-default]{meta='title="app/Admin/OrderResource.php"'}

If the default depends on who is creating the record, pass a function to :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`]. In this example, staff start with Pickup and admins start with Standard:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-6]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/radio.php#forms/checkbox-list/radio-6]{meta='title="app/Admin/OrderResource.php"'}

A default never changes a record that already exists.

## Adding descriptions

If a label isn't enough, you may show a line of text under each option using the :rust[`descriptions`]:go[`Descriptions`]:php[`descriptions`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-7]{meta='title="src/admin/resources/orders.rs" preview="A Shipping method radio with a description under each option, and Express chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/radio.php#forms/checkbox-list/radio-7]{meta='title="app/Admin/OrderResource.php"'}

You may leave out the options that need no explanation.

## Drawing the options as cards

If a choice matters, you may give each option a card of its own using the :rust[`cards`]:go[`Cards`]:php[`cards`] method. The :rust[`enum_icons` method]:go[`EnumIcons` method]:php[`icons` method] adds an icon to each card:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-cards]{meta='title="src/admin/resources/orders.rs" preview="Standard, Express and Pickup as cards, each with an icon and a description, and Express chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-cards]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/radio.php#forms/checkbox-list/radio-cards]{meta='title="app/Admin/OrderResource.php"'}

A click anywhere on a card chooses its option. The cards are stacked, and you may put them in [columns](#showing-the-options-in-columns) too.

:::rust
The [enums page](../resources/enums.md#choosing-the-icons) shows how to give each variant an icon. If your options aren't an enum, pass pairs to the `icons` method instead, such as `[("standard", Icon::Truck)]`. Only cards show an icon.
:::

:::go
The [enums page](../resources/enums.md#choosing-the-icons) shows how to give each constant an icon. If your options aren't an enum, pass a map to the `Icons` method instead, such as `map[string]schema.Icon{"standard": schema.IconTruck}`. An icon needs `Cards`, so the panel refuses to start if you leave it out.
:::

:::php
Each key is an option's value. The cards show the icons of an [enum that has them](../resources/enums.md#choosing-the-icons) without this call, and `withoutIcons` leaves them out. Only cards show an icon.
:::

## Disabling options

Sometimes you want to show an option without letting anyone choose it. You may do this using the :rust[`disabled_options_with`]:go[`DisabledOptionsFunc`]:php[`disabledOptions`] method. In this example, nobody can collect an order while the counter is closed:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-8]{meta='title="src/admin/resources/orders.rs" preview="A Shipping method radio with Express chosen and Pickup faded, since it is disabled."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-8]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/radio.php#forms/checkbox-list/radio-8]{meta='title="app/Admin/OrderResource.php"'}

The server refuses a disabled option too. A record that already has the option keeps it until someone chooses another. The same is true of an option that you remove from the list, which the field then shows by its value.

:::rust
Your function runs for each request and receives each value as text. Its second argument gives you the user and their language, so you may disable an option for some people only.
:::

:::go
Your function runs for each request and receives each value as text. You may read the user from its context, so you may disable an option for some people only.
:::

:::php
If the answer depends on the user, pass a function to `disabledOptionsUsing` instead. It runs for each request and receives each value as text.
:::

## Arranging the options

### Showing the options in a row

By default, the options are stacked. You may put them beside each other using the :rust[`inline`]:go[`Inline`]:php[`inline`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-9]{meta='title="src/admin/resources/orders.rs" preview="Standard, Express and Pickup beside each other, with Express chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-9]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/radio.php#forms/checkbox-list/radio-9]{meta='title="app/Admin/OrderResource.php"'}

### Showing the options in columns

For a longer list, you may split the options into columns using the :rust[`columns`]:go[`Columns`]:php[`columns`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-10]{meta='title="src/admin/resources/orders.rs" preview="Five statuses in two columns that fill row by row, with Shipped chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-10]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/radio.php#forms/checkbox-list/radio-10]{meta='title="app/Admin/OrderResource.php"'}

If the form is too narrow, the radio shows fewer columns. To choose the number for each width yourself, :rust[pass a `Responsive` value]:go[use the `ResponsiveColumns` method]:php[pass an array], as you may for a [checkbox list](checkbox-list.md#responsive-columns). An inline radio ignores its columns.

### Filling the columns from top to bottom

By default, the options fill each row before the next. You may fill the first column before the second using the :rust[`grid_direction`]:go[`GridDirection`]:php[`gridDirection`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/radio.rs#forms/checkbox-list/radio-11]{meta='title="src/admin/resources/orders.rs" preview="Five statuses in two columns that fill from top to bottom, with Shipped chosen."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/radio/admin/orders.go#forms/checkbox-list/radio-11]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/radio.php#forms/checkbox-list/radio-11]{meta='title="app/Admin/OrderResource.php"'}

## Available methods

A radio also has the [methods that all fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Choices | `options`, `enum_options` | `Options`, `EnumOptions` | `options`, `Radio::enum` | Supply value and label pairs or enum choices. |
| Dependent choices | `options_with` | `OptionsFunc` | `optionsUsing` | Load the options from the values of other fields. |
| Yes and no | `boolean` | `Boolean` | `Radio::boolean` | Offer both states of a boolean. |
| Starting option | `default`, `default_with` | `Default`, `DefaultFunc` | `default`, `defaultUsing` | Choose an option in advance on the create page. |
| Details | `descriptions` | `Descriptions` | `descriptions` | Explain each option under its label. |
| Cards | `cards` | `Cards` | `cards` | Draw each option as a card. |
| Icons | `icons`, `enum_icons` | `Icons`, `EnumIcons` | `icons`, `withoutIcons` | Show an icon on each card. |
| Unavailable choices | `disabled_options_with` | `DisabledOptionsFunc` | `disabledOptions`, `disabledOptionsUsing` | Show options that nobody can choose or save. |
| Row | `inline` | `Inline` | `inline` | Put the options beside each other. |
| Columns | `columns` | `Columns`, `ResponsiveColumns` | `columns` | Split the options into columns. |
| Fill direction | `grid_direction` | `GridDirection` | `gridDirection` | Fill the columns across or down. |
