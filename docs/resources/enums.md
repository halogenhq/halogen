---
title: Enums
description: Give each value of an enum a label, a color, an icon and a description, and show them across the panel.
---

## Introduction

Many columns hold one of a few values, such as the status of an order. If you write those values as an enum, each one may bring its own label, color and icon. You choose them once, and your forms, tables and charts show them alike:

::include[../../rust/examples/shop/docs/resources-structure/src/enums.rs#resources/enums/1]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/resources/enums/models/order.go#resources/enums/1]{meta='title="models/order.go"'}

::include[../../php/examples/shop/docs/app/Enums/OrderStatus.php#resources/enums/1]{meta='title="app/Enums/OrderStatus.php"'}

:::rust
Each trait has a derive of its own, and you only need the ones that you use. `HasOptions` lists the variants in the order you declare them, and it needs `HasLabel`. The derives take an enum whose variants hold no data.
:::

:::go
Halogen looks for the methods `Label`, `Color` and `Icon`, and you only need the ones that you use. Go can't list the constants of a type, so keep them in a slice such as `OrderStatuses`.
:::

:::php
Both interfaces are optional. Your model has to [cast the column](https://laravel.com/docs/eloquent-mutators#enum-casting) to the enum.
:::

A list may then show the status in a badge:

::include[../../rust/examples/shop/docs/tables-columns/src/text_column/mod.rs#tables/text-column/26]{meta='title="src/admin/resources/orders.rs" preview="A Status column of badges with the statuses’ labels and colors: Shipped in the primary color, Processing in blue and Pending in amber."'}

::include[../../go/examples/shop/docs/tables/text-column/admin/columns.go#tables/text-column/26]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/text-column.php#tables/text-column/26]{meta='title="app/Admin/OrderResource.php"'}

:::php
The badge also shows the icon of an enum that [implements `HasIcon`](#choosing-the-icons).
:::

## Writing the labels

:::rust
`HasLabel` makes each label from the name of the variant, so `InReview` reads "In review". For other words, write them in `#[label]`:
:::

:::go
The `Label` method returns the words that your team sees:
:::

:::php
By default, each label is the name of the case in words, so `InReview` reads "In review". For other words, implement the `HasLabel` interface, which asks for a `label` method:
:::

::include[../../rust/examples/shop/src/models/customer.rs#resources/enums/labels]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/models/customer.go#resources/enums/labels]{meta='title="models/customer.go"'}

::include[../../php/examples/shop/app/Enums/ContactChannel.php#resources/enums/labels]{meta='title="app/Enums/ContactChannel.php"'}

The label is only what people read. The database, the form and the address of a filtered list hold the value, such as `sms`, so you may change a label at any time.

:::rust
If your panel has several languages, write the labels in English and put their translations in your [language files](../panels/languages.md#translating-your-own-texts).
:::

:::go
If your panel has several languages, write the labels in English and put their translations in your [language files](../panels/languages.md#translating-your-own-texts).
:::

:::php
If your panel has several languages, return each label through Laravel's `__` function, as in `__('Phone')`. A label that comes from the name of the case needs nothing more than its translation in your [language files](../panels/languages.md#translating-your-own-texts).
:::

## Choosing the colors

:::rust
`HasColor` reads the `#[color]` of each variant, which every variant needs. It takes the name of a `halogen::Color`, such as `Success`.
:::

:::go
The `Color` method returns a `schema.Color` for each value, such as `schema.ColorSuccess`.
:::

:::php
The `HasColor` interface asks for a `color` method, which returns a `Color` for each case. It may also return a `CustomColor` that you [added to the panel](../panels/appearance.md#adding-a-color).
:::

A badge, a toggle button and the heading of a [board](../tables/board.md) show the color:

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/colors]{meta='title="src/admin/resources/orders.rs" preview="Five columns with a colored dot before each heading, from amber for Pending to red for Cancelled."'}

::include[../../go/examples/shop/docs/tables/board/admin/boards.go#tables/board/colors]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/board.php#tables/board/colors]{meta='title="app/Admin/OrderResource.php"'}

Choose a color for what it means, such as red for a cancelled order. The [appearance page](../panels/appearance.md#colors) says what each of them is for.

## Choosing the icons

:::rust
`HasIcon` reads the `#[icon]` of each variant, which every variant needs. It takes the name of a `halogen::Icon`, such as `Truck`.
:::

:::go
The `Icon` method returns a `schema.Icon` for each value, such as `schema.IconTruck`.
:::

:::php
The `HasIcon` interface asks for an `icon` method, which returns an `Icon` for each case. It may also return a `CustomIcon` from [your own icon set](../panels/appearance.md#icon-sets).
:::

Here, the page of a customer shows how they may be contacted:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/mod.rs#infolists/icon-entry/11]{meta='title="src/admin/resources/customers.rs" preview="A mail icon beside Email and a speech bubble beside SMS."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/customers.go#infolists/icon-entry/11]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/infolists/icon-entry.php#infolists/icon-entry/11]{meta='title="app/Admin/CustomerResource.php"'}

:::php
An enum with `HasIcon` shows its icons in every place that [reads the enum](#what-reads-an-enum), such as a badge. To leave them out of one place, call `withoutIcons` there, as in `TextColumn::enum($order->status)->badge()->withoutIcons()`. An icon column and an icon entry always show them.
:::

## Adding descriptions

If a label isn't enough, a [select](../forms/select.md#adding-descriptions), a [radio](../forms/radio.md#adding-descriptions) and a [checkbox list](../forms/checkbox-list.md) may show a line of text under each option. :rust[Derive `HasDescription`, and write the text in `#[description]`:]:go[Keep the texts beside the enum, by value:]:php[Keep the texts in the enum, by value:]

::include[../../rust/examples/shop/src/models/customer.rs#resources/enums/descriptions]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/models/customer.go#resources/enums/descriptions]{meta='title="models/customer.go"'}

::include[../../php/examples/shop/app/Enums/Newsletter.php#resources/enums/descriptions]{meta='title="app/Enums/Newsletter.php"'}

:rust[A variant without a description shows its label alone. Pass the descriptions to the field using its `descriptions` method:]:go[Pass them to the field using its `Descriptions` method:]:php[Pass them to the field using its `descriptions` method:]

::include[../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/16]{meta='title="src/admin/resources/customers.rs" preview="An open Newsletters select with a line of text under each newsletter."'}

::include[../../go/examples/shop/docs/forms/select/admin/customer_forms.go#forms/select/16]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/select.php#forms/select/16]{meta='title="app/Admin/CustomerResource.php"'}

## When a row holds another value [#unknown-values]

:::rust
An enum knows only its own variants. If another application or an old import wrote a value that isn't among them, Laravel can't read the row, and the whole list answers `500`. An empty text is such a value too.
:::

:::go
If another application or an old import wrote a value that isn't among your constants, the panel still opens. It shows the value as it's stored, without a label or a color.
:::

:::php
An enum knows only its own cases. If another application or an old import wrote a value that isn't among them, Laravel's cast throws an error, and the whole list answers `500`. An empty text is such a value too.
:::

To find such rows, ask the database which values the column holds:

```sql
select status, count(*) from orders group by status;
```

Then correct the rows, or add the missing :rust[variant]:go[constant]:php[case] to your enum.

## What reads an enum

:::rust
Name each part that you want to show. `OrderStatus::options()`, `OrderStatus::colors()` and `OrderStatus::icons()` return the pairs for a method that takes them, such as `icons` on a select.
:::

:::go
Name each part that you want to show, and pass the constants, as in `EnumColors(models.OrderStatuses...)`. The options appear in the order you pass them.
:::

:::php
One method reads all that your enum has. To change a color or an icon in one place, call `colors` or `icons` after it with the values you want to change.
:::

| Where | Rust | Go | PHP | Shows |
|---|---|---|---|---|
| [Select](../forms/select.md) | `enum_options`, `icons` | `EnumOptions`, `EnumIcons` | `Select::enum` | Label, icon |
| [Radio](../forms/radio.md) | `enum_options`, `enum_icons` | `EnumOptions`, `EnumIcons` | `Radio::enum` | Label, and the icon on cards |
| [Checkbox list](../forms/checkbox-list.md) | `enum_options`, `enum_icons` | `EnumOptions`, `EnumIcons` | `CheckboxList::enum` | Label, and the icon on cards |
| [Toggle buttons](../forms/toggle-buttons.md) | `enum_options`, `enum_colors`, `enum_icons` | `EnumOptions`, `EnumColors`, `EnumIcons` | `ToggleButtons::enum` | Label, color, icon |
| [Text column](../tables/text-column.md) | `enum_labels`, `enum_colors`, `enum_icons` | `EnumLabels`, `EnumColors`, `EnumIcons` | `TextColumn::enum` | Label, color, icon |
| [Icon column](../tables/icon-column.md) | `enum_labels`, `enum_colors`, `enum_icons` | `EnumLabels`, `EnumColors`, `EnumIcons` | `IconColumn::enum` | Label, color, icon |
| [Text entry](../infolists/text-entry.md) | `enum_labels`, `enum_colors`, `enum_icons` | `EnumLabels`, `EnumColors`, `EnumIcons` | `TextEntry::enum` | Label, color, icon |
| [Icon entry](../infolists/icon-entry.md) | `enum_labels`, `enum_colors`, `enum_icons` | `EnumLabels`, `EnumColors`, `EnumIcons` | `IconEntry::enum` | Label, color, icon |
| [Select column](../tables/editable-columns.md) | `enum_options` | `EnumOptions` | `SelectColumn::enum` | Label |
| [Select filter](../tables/filters.md#select-filter) | `enum_options` | `EnumOptions` | `SelectFilter::enum` | Label |
| [Query builder](../tables/query-builder.md) | `options` | `EnumOptions` | `SelectConstraint::enum` | Label |
| [Grouping](../tables/grouping.md#naming-each-group) | `labels` | `EnumLabels` | `Group::enum` | Label |
| [Board](../tables/board.md) | `Board::new`, `colors`, `icons` | `Columns`, `EnumColors`, `EnumIcons` | `Board::enum` | Label, color, icon |
| [Partition chart](../widgets/charts.md) | `Partition::of` | `EnumOptions` | `Partition::by` | Label |
