---
title: Checkbox List
description: Let your team check several options from a list that is always in view.
type: reference
related:
  - forms/select
  - forms/relationship-select
  - forms/toggle-buttons
  - forms/fields
filament: CheckboxList
api:
  rust: halogen::form::CheckboxList
  go: halogenhq.dev/halogen/form.CheckboxList
---

## Introduction

A checkbox list lets your team choose several options, with every option in view. You may pass the options to the :rust[`options`]:go[`Options`]:php[`options`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/mod.rs#forms/checkbox-list/3]{meta='title="src/admin/resources/customers.rs" preview="A Newsletters list with What’s new this week and Sales and coupons, both checked."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/3]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/checkbox-list.php#forms/checkbox-list/3]{meta='title="app/Admin/CustomerResource.php"'}

The values of the checked boxes are saved as a list, so the column must be able to hold one, such as :rust[`Json<Vec<String>>`]:go[`db.JSON[[]string]`]:php[a JSON column that your model casts to `array`]. When the form is submitted, Halogen checks that each value is one of the options.

If you have many options, a [select](select.md#selecting-multiple-options) takes less space. If your team should choose only one, use a [radio](radio.md).

Like every field, a checkbox list also has methods such as :rust[`label`]:go[`Label`]:php[`label`] and :rust[`required`]:go[`Required`]:php[`required`]. You may read about them on the [fields page](fields.md).

## Defining options

### Using an enum

If your options are an enum, you don't need to write the labels again. :rust[The `enum_options` method offers every variant with its label:]:go[Pass the constants to the `EnumOptions` method, which reads the label of each one:]:php[The `CheckboxList::enum` method offers every case with its label:]

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/mod.rs#forms/checkbox-list/4]{meta='title="src/admin/resources/customers.rs" preview="A Newsletters list with New arrivals and Offers checked, and Back in stock not."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/4]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/checkbox-list.php#forms/checkbox-list/4]{meta='title="app/Admin/CustomerResource.php"'}

:::rust
The enum must derive `HasOptions`, which lists its variants, and `HasLabel`, which gives each one a label. The options appear in the order you declare the variants.
:::

:::go
The options appear in the order you pass the constants, and each label comes from the enum's `Label` method.
:::

:::php
To use an enum, cast the column with `AsEnumCollection::of(Newsletter::class)` in your model. The options appear in the order you declare the cases. By default, each label is the case's name in words, so `NewArrivals` reads "New arrivals". If you would like other words, implement the `HasLabel` interface on your enum.
:::

### Grouping options

You may put related options under a heading using the :rust[`option_groups`]:go[`OptionGroups`]:php[`optionGroups`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/mod.rs#forms/checkbox-list/option-groups]{meta='title="src/admin/resources/customers.rs" preview="New arrivals and Back in stock under a Products heading, then Offers under a Savings heading."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/option-groups]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/checkbox-list.php#forms/checkbox-list/option-groups]{meta='title="app/Admin/CustomerResource.php"'}

:::rust
Each group is a pair of its heading and its options.
:::

:::go
`form.NewOptionGroup` takes the heading, then the options. If the options are an enum, call `EnumOptions` on the group with the constants instead.
:::

:::php
Each key is a heading, and its value holds the options under it.
:::

You may leave some options out of the groups by adding them with :rust[`options`]:go[`Options`]:php[`options`], and they come first. A value may only appear once, even when the options are in different groups.

## Setting the default options

You may check some options in advance on the create page using the :rust[`default`]:go[`Default`]:php[`default`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/mod.rs#forms/checkbox-list/5]{meta='title="src/admin/resources/customers.rs" preview="A Newsletters list with New arrivals and Back in stock checked, and Offers not."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/5]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/checkbox-list.php#forms/checkbox-list/5]{meta='title="app/Admin/CustomerResource.php"'}

If the default depends on who is creating the record, pass a function to :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`]. When staff add a customer here, New arrivals is checked. When an admin adds one, every box starts unchecked:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/mod.rs#forms/checkbox-list/default-with]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/default-with]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/checkbox-list.php#forms/checkbox-list/default-with]{meta='title="app/Admin/CustomerResource.php"'}

A default is only used when creating a record. It never changes a record that already exists.

## Selecting all options at once

If your team often checks every option, you may add a "Select all" link using the :rust[`bulk_toggleable`]:go[`BulkToggleable`]:php[`bulkToggleable`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/mod.rs#forms/checkbox-list/bulk-toggleable]{meta='title="src/admin/resources/customers.rs" preview="A Newsletters list with a Select all link above its three options."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/bulk-toggleable]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/checkbox-list.php#forms/checkbox-list/bulk-toggleable]{meta='title="app/Admin/CustomerResource.php"'}

Once every option is checked, the link reads "Deselect all". It leaves disabled options alone. If the list is being searched, it only changes the options in view.

The link doesn't appear when the list has a [maximum](#limiting-the-number-of-options).

## Limiting the number of options

You may set how many options your team may check using the :rust[`max_items`]:go[`MaxItems`]:php[`maxItems`] method. Once they reach the limit, the other boxes are disabled:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/mod.rs#forms/checkbox-list/8]{meta='title="src/admin/resources/customers.rs" preview="A Newsletters list with two options checked and the third faded, since two is the limit."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/8]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/checkbox-list.php#forms/checkbox-list/8]{meta='title="app/Admin/CustomerResource.php"'}

To set the lowest number, use the :rust[`min_items`]:go[`MinItems`]:php[`minItems`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/mod.rs#forms/checkbox-list/min-items]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/min-items]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/checkbox-list.php#forms/checkbox-list/min-items]{meta='title="app/Admin/CustomerResource.php"'}

A form with nothing checked sends an empty list, which is below the minimum, so Halogen refuses it. The minimum is only skipped when a request leaves the field out or sends `null`.

### Limiting the size of a request

To protect your server, Halogen refuses a request that sends more than 500 values for the field. It checks this before any other rule. You may change this number using the :rust[`max_items_for_processing`]:go[`MaxItemsForProcessing`]:php[`maxItemsForProcessing`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/mod.rs#forms/checkbox-list/max-items-for-processing]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/max-items-for-processing]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/checkbox-list.php#forms/checkbox-list/max-items-for-processing]{meta='title="app/Admin/CustomerResource.php"'}

## Disabling options

Sometimes you want to show an option without letting anyone check it. You may do this using the :rust[`disabled_options_with`]:go[`DisabledOptionsFunc`]:php[`disabledOptions`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/mod.rs#forms/checkbox-list/7]{meta='title="src/admin/resources/customers.rs" preview="A Newsletters list with the Back in stock box faded, since it is disabled."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/7]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/checkbox-list.php#forms/checkbox-list/7]{meta='title="app/Admin/CustomerResource.php"'}

Halogen checks this on the server too, so nobody can submit the value by hand.

:::rust
Your function runs for each request. Its second argument gives you the user and their language, so you may disable an option for some people only.
:::

:::go
Your function runs for each request. You may read the user from its context, so you may disable an option for some people only.
:::

:::php
If the answer depends on the user, pass a function to `disabledOptionsUsing` instead. It receives each value as text and runs for each request.
:::

## Adding descriptions

If a label isn't enough, you may show a line of text under each option using the :rust[`descriptions`]:go[`Descriptions`]:php[`descriptions`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/mod.rs#forms/checkbox-list/6]{meta='title="src/admin/resources/customers.rs" preview="A Newsletters list with a line of text under each newsletter."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/6]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/checkbox-list.php#forms/checkbox-list/6]{meta='title="app/Admin/CustomerResource.php"'}

## Arranging the options in columns

By default, the options are stacked. You may split them into columns using the :rust[`columns`]:go[`Columns`]:php[`columns`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/mod.rs#forms/checkbox-list/columns]{meta='title="src/admin/resources/customers.rs" preview="New arrivals and Offers side by side, with Back in stock on the next row."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/columns]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/checkbox-list.php#forms/checkbox-list/columns]{meta='title="app/Admin/CustomerResource.php"'}

Halogen shows fewer columns when the form is too narrow for them.

### Changing the columns with the width [#responsive-columns]

:::rust
If you would like to choose the number for each width yourself, pass a `Responsive` value. This list has one column, and three once its container is at least `Md` wide:
:::

:::go
If you would like to choose the number for each width yourself, use the `ResponsiveColumns` method. This list has one column, and three once its container is at least `MD` wide:
:::

:::php
If you would like to choose the number for each width yourself, pass an array of sizes. This list has one column, and three once its container is at least `md` wide:
:::

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/mod.rs#forms/checkbox-list/9]{meta='title="src/admin/resources/customers.rs" preview="The three newsletters side by side in one row."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/9]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/checkbox-list.php#forms/checkbox-list/9]{meta='title="app/Admin/CustomerResource.php"'}

### Filling the columns from top to bottom

By default, the options fill each row from the start. You may fill the first column before the second using the :rust[`grid_direction`]:go[`GridDirection`]:php[`gridDirection`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/mod.rs#forms/checkbox-list/grid-direction]{meta='title="src/admin/resources/customers.rs" preview="New arrivals above Offers in the first column, with Back in stock in the second."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/customers.go#forms/checkbox-list/grid-direction]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/checkbox-list.php#forms/checkbox-list/grid-direction]{meta='title="app/Admin/CustomerResource.php"'}

## Choosing related records

If your options are records in a many-to-many relationship, you may show a checkbox for each one. Pass the relationship and the column to show as the label to :rust[`CheckboxList::belongs_to_many`]:go[`form.NewBelongsToManyCheckboxList`]:php[`CheckboxList::belongsToMany`]. You may also add a search box using the :rust[`searchable`]:go[`Searchable`]:php[`searchable`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/mod.rs#forms/checkbox-list/10]{meta='title="src/admin/resources/products.rs" preview="Six tags in columns under a search box, with Wireless, Noise cancelling, Bestseller and Travel checked."'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/products.go#forms/checkbox-list/10]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/checkbox-list.php#forms/checkbox-list/10]{meta='title="app/Admin/ProductResource.php"'}

When the form is saved, Halogen adds and removes rows in the join table to match the checked boxes. The records come from the related model's resource, so register that resource in your panel.

The search runs in the browser and looks at the labels. It works with any checkbox list, not only with related records.

:::warning
The list shows the first 50 records, in the order of their labels. If you have more, use a [relationship select](relationship-select.md#many-to-many-relationships), which searches all of them.
:::

A list of related records doesn't take fixed options or disabled options.

## Loading and saving the options yourself [#store-related-values]

Sometimes neither a column nor a relationship holds the checked values. For example, you may keep them in a table that another package manages. In that case, you may write a [related value](../customization/custom-components.md), which loads the options and saves the choice.

:::rust
Implement `RelatedValue` for your type, set `OPTIONS` to `true` and return the options from its `options` method. Then pass a name and your type to `CheckboxList::related`:
:::

:::go
Your type must implement `form.RelatedValue`, with its `Load` and `Save` methods, and `form.RelatedOptioner`, with its `Options` method. Then pass it to `form.NewRelatedCheckboxList` with a pointer to a field tagged `db:"-"`:
:::

:::php
Extend `RelatedValue`, implement the `OffersOptions` interface and return the options from its `options` method. Then pass a name and your value to `CheckboxList::related`:
:::

::include[../../rust/examples/shop/docs/forms-fields/src/checkbox_list/mod.rs#forms/checkbox-list/related]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/checkbox-list/admin/products.go#forms/checkbox-list/related]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/RelatedValues/Options/TagSlugs.php#forms/checkbox-list/related]{meta='title="app/Admin/TagSlugs.php"'}

::include[../../php/examples/shop/docs/forms/checkbox-list.php#forms/checkbox-list/related]{meta='title="app/Admin/ProductResource.php"'}

:rust[`load`]:go[`Load`]:php[`load`] returns the saved values of each record, and :rust[`save`]:go[`Save`]:php[`save`] receives the values that your team checked. Halogen saves them in the same transaction as the record, so a failure undoes both.

The options can differ for each record and user. In this example, only an admin can add the "On sale" tag.

:::rust
Build the list with `RelatedOptions::new`. Add options with its `options` method, and add options under a heading with `group`. Each one is a `RelatedOption::new` with a value and a label. You may give it a line of text with `description`, or stop anyone from checking it with `disabled`.
:::

:::go
`Options` returns a `schema.CheckboxListOptions`. Its `Options` field holds the options, and its `OptionGroups` field holds the ones under a heading. You may give an option a line of text with its `Description` field. To stop anyone from checking an option, add its value to `DisabledOptions`.
:::

:::php
Build the list with `Options::make`. It takes labels by value, or options from `Option::make`. Add options under a heading with `group`. You may give an option a line of text with `description`, or stop anyone from checking it with `disabled`.
:::

If a value isn't offered or is disabled, nobody can add it. A record that already holds the value may keep it. Halogen checks this first, then calls the :rust[`check`]:go[`Check`]:php[`check`] method of your type, if you wrote one.

These lists take their options from your type alone, so methods such as :rust[`options`, `option_groups`, `descriptions` and `disabled_options_with`]:go[`Options`, `OptionGroups`, `Descriptions` and `DisabledOptionsFunc`]:php[`options`, `optionGroups`, `descriptions` and `disabledOptionsUsing`] don't apply to them.

## Available methods

This table lists every method on this page. A checkbox list also has the [methods that all fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Choices | `options`, `enum_options`, `option_groups` | `Options`, `EnumOptions`, `OptionGroups` | `options`, `CheckboxList::enum`, `optionGroups` | Supply value and label pairs, enum choices or named groups. |
| Starting options | `default`, `default_with` | `Default`, `DefaultFunc` | `default`, `defaultUsing` | Check options in advance on the create page. |
| Bulk selection | `bulk_toggleable` | `BulkToggleable` | `bulkToggleable` | Add a link that checks or clears every option. |
| Count | `min_items`, `max_items` | `MinItems`, `MaxItems` | `minItems`, `maxItems` | Bound the number of checked options. |
| Request limit | `max_items_for_processing` | `MaxItemsForProcessing` | `maxItemsForProcessing` | Change the 500-value processing limit. |
| Unavailable choices | `disabled_options_with` | `DisabledOptionsFunc` | `disabledOptions`, `disabledOptionsUsing` | Show options that nobody can check or save. |
| Details | `descriptions` | `Descriptions` | `descriptions` | Explain each option under its label. |
| Columns | `columns` | `Columns`, `ResponsiveColumns` | `columns` | Split the options into columns. |
| Fill direction | `grid_direction` | `GridDirection` | `gridDirection` | Fill the columns across or down. |
| Search | `searchable` | `Searchable` | `searchable` | Filter the options by their label. |
| Related records | `CheckboxList::belongs_to_many` | `NewBelongsToManyCheckboxList` | `CheckboxList::belongsToMany` | Save the choice through a join table. |
| Custom storage | `CheckboxList::related` | `NewRelatedCheckboxList` | `CheckboxList::related` | Load the options and save the choice in your own code. |
