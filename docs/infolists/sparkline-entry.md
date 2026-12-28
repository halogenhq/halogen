---
title: Sparkline Entry
description: Draw how a record's numbers change over time as a small line on its page.
type: reference
related:
  - infolists/entries
  - infolists/color-and-progress-entries
  - tables/sparkline-column
  - widgets/charts
api:
  rust: halogen::entries::SparklineEntry
  go: halogenhq.dev/halogen/entries.SparklineEntry
  php: Halogen\Entries\SparklineEntry
---

## Introduction

A sparkline entry draws a small line of how something changes over time. For example, a customer's page may show whether they order more or less often than before. Pass :rust[the relationship and its date]:go[the relationship and a function that returns its date]:php[the date of the related records] to :rust[`SparklineEntry::trend`]:go[`entries.NewSparklineEntry`]:php[`SparklineEntry::trend`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/sparkline_entry.rs#infolists/sparkline-entry/1]{meta='title="src/admin/resources/customers.rs" preview="Orders per month above a line with several peaks."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/customer_resource.go#infolists/sparkline-entry/1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Infolists/SparklineEntry/CustomerResource.php#infolists/sparkline-entry/1]{meta='title="app/Admin/CustomerResource.php"'}

The line has no axes or numbers. If your team needs to read the values, use a [chart](../widgets/charts.md). A screen reader announces the lowest, the highest and the last value.

Halogen makes the default label from the names of the relationship and the date, so you'll usually want to write your own using :rust[`label`]:go[`Label`]:php[`label`].

:::rust
Write the relationship as a path, such as `Customer::orders`, inside the resource's own `infolist` method. The resource reads the relationship's name from there.
:::

:::go
Pass a pointer to the relationship and the name of the date column. The relationship may be a `has_many`, a `morph_many` or one through a join table. Halogen checks both when the panel registers.
:::

:::php
The relationship may be a `HasMany`, a `MorphMany` or a `BelongsToMany`. Halogen checks it when the panel starts.
:::

If the panel has a resource for the related records, the line only counts those the user may see. Someone who can't list them sees the entry's [placeholder](entries.md#explaining-a-value).

This entry only works in an infolist, because a form doesn't load related records. To draw a line in each row of a list, use a [sparkline column](../tables/sparkline-column.md).

## Choosing the period

By default, the line has a point for each of the last 30 days:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/sparkline_entry.rs#infolists/sparkline-entry/days]{meta='title="src/admin/resources/customers.rs" preview="Orders in the last 30 days above a flat line with one peak in the middle."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/sparkline_entry.go#infolists/sparkline-entry/days]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/infolists/sparkline-entry.php#infolists/sparkline-entry/days]{meta='title="app/Admin/CustomerResource.php"'}

If your customers order less often, a day is too short to show a pattern. You may choose a longer step using :rust[`per`]:go[`Per`]:php[`per`] and the number of points using :rust[`last`]:go[`Last`]:php[`last`]. The first example on this page draws 12 months, so it covers a year. A point may also stand for a minute, an hour, a week or a year.

The last point is the current day or month, so it may still grow. A period without orders is 0. Weeks start on Monday, and every day, week, month or year starts at midnight in the [user's time zone](../panels/languages.md#time-zones).

## Adding up a value

By default, the line counts the related records. To draw what the customer spent instead, pass the order's total to :rust[`sum`]:go[`Sum`]:php[`sum`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/sparkline_entry.rs#infolists/sparkline-entry/sum]{meta='title="src/admin/resources/customers.rs" preview="Spent per month above a line that ends at its highest peak."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/sparkline_entry.go#infolists/sparkline-entry/sum]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/infolists/sparkline-entry.php#infolists/sparkline-entry/sum]{meta='title="app/Admin/CustomerResource.php"'}

You may use :rust[`avg`]:go[`Avg`]:php[`avg`], :rust[`min`]:go[`Min`]:php[`min`] and :rust[`max`]:go[`Max`]:php[`max`] in the same way for the average, the smallest or the largest value. The column must hold numbers.

An infolist may only hold one trend for the same relationship and date. For example, you can't show the orders per month and the amount per month side by side.

## Changing the color

The line has the primary color. You may choose another using the :rust[`color`]:go[`Color`]:php[`color`] method:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/sparkline_entry.rs#infolists/sparkline-entry/color]{meta='title="src/admin/resources/customers.rs" preview="Orders per month above a green line."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/sparkline_entry.go#infolists/sparkline-entry/color]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/infolists/sparkline-entry.php#infolists/sparkline-entry/color]{meta='title="app/Admin/CustomerResource.php"'}

## Loading the numbers from another service

If the numbers live somewhere else, use :rust[`SparklineEntry::loaded`]:go[`entries.NewLoadedSparklineEntry`]:php[`SparklineEntry::loaded`]. Give the entry a name:rust[, a function that returns the key to look up]:go[, a function that returns the key to look up] and a function that loads the numbers. Here, an analytics service counts the visits to each product:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/sparkline_entry.rs#infolists/sparkline-entry/loaded]{meta='title="src/admin/resources/products.rs" preview="Visits a day above a line that rises and falls every week."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/visits.go#infolists/sparkline-entry/loaded]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/infolists/sparkline-entry.php#infolists/sparkline-entry/loaded]{meta='title="app/Admin/ProductResource.php"'}

::include[../../php/examples/shop/docs/app/Tables/DailyViews.php#infolists/sparkline-entry/loaded]{meta='title="app/Admin/DailyViews.php"'}

:rust[The second function, `daily_views`, receives a list of keys and returns the numbers for each, with the oldest first.]:go[The second function, `dailyViews`, receives a list of keys and returns the numbers for each, with the oldest first.]:php[The function receives a collection of products and returns the numbers of each by its key, with the oldest first.] You may share it with a [sparkline column](../tables/sparkline-column.md#loading-the-numbers-from-elsewhere), which asks for a whole page at once. On the View page, the :rust[list holds one key]:go[list holds one key]:php[collection holds one product].

If the answer leaves the key out, the entry shows its :rust[`placeholder`]:go[`Placeholder`]:php[`placeholder`].

:::rust
Your function decides on the numbers, so `per`, `last` and `sum` aren't available here.
:::

:::go
Your function decides on the numbers, so `Per`, `Last` and `Sum` don't apply here. The panel fails to start if you call one of them.
:::

:::php
Your function decides on the numbers, so `per`, `last` and `sum` don't apply here. The panel fails to start if you call one of them.
:::

## Available methods

A sparkline entry also has the [methods that entries share](entries.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Related records | `SparklineEntry::trend` | `NewSparklineEntry` | `SparklineEntry::trend` | Draw related records over time. |
| Period | `per`, `last` | `Per`, `Last` | `per`, `last` | Choose the step between two points and how many to draw. |
| Value | `count`, `sum`, `avg`, `min`, `max` | `Count`, `Sum`, `Avg`, `Min`, `Max` | `sum`, `avg`, `min`, `max` | Count the records or work out a value from them. |
| Your own numbers | `SparklineEntry::loaded` | `NewLoadedSparklineEntry` | `SparklineEntry::loaded` | Load the numbers by key. |
| Color | `color` | `Color` | `color` | Choose the color of the line. |
