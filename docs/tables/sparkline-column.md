---
title: Sparkline Column
description: Draw how a record's numbers change over time as a small line in its row.
type: reference
related:
  - tables/columns
  - tables/progress-column
  - tables/relationship-columns
  - widgets/charts
api:
  rust: halogen::table::SparklineColumn
  go: halogenhq.dev/halogen/table.SparklineColumn
  php: Halogen\Table\SparklineColumn
---

## Introduction

A count tells you how many orders a customer has placed, but not whether they still buy from you. A sparkline column draws their orders over time as a small line. Pass :rust[the relationship and its date]:go[the relationship and a function that returns its date]:php[the date of the related records] to :rust[`SparklineColumn::trend`]:go[`table.NewSparklineColumn`]:php[`SparklineColumn::trend`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/sparkline_column.rs#tables/sparkline-column/1]{meta='title="src/admin/resources/customers.rs" preview="Customers beside a line of their orders per month: several peaks for Ethan Carter, and one at the end for Poppy Turner."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/customers.go#tables/sparkline-column/1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Tables/SparklineColumn/CustomerResource.php#tables/sparkline-column/1]{meta='title="app/Admin/CustomerResource.php"'}

The line has no axes or numbers. If your team needs to read the values, use a [chart](../widgets/charts.md). A screen reader announces the lowest, the highest and the last value.

One query reads the orders of every customer on the page, so a long page doesn't mean a query for each row.

Your team can't sort or search by this column, and an [export](../resources/exporting.md) leaves it out.

:::go
The relationship must lead to several records. It may be a `has_many`, a `morph_many` or a relationship through a join table.
:::

:::php
The relationship must lead to several records. It may be a `HasMany`, a `MorphMany` or a `BelongsToMany`.
:::

:::rust
The line includes every related record that isn't in the trash, even those the user may not view. In a panel with tenants, it also includes related records of other tenants. If that is private, [restrict the column](columns.md#restricting-access-to-a-column).
:::

:::go
The line includes every related record that isn't in the trash, even those the user may not view. In a panel with tenants, it also includes related records of other tenants. If that is private, [restrict the column](columns.md#restricting-access-to-a-column).
:::

:::php
If the panel has a resource for the related records, the line only counts those the user may see. Someone who can't list them sees the cell's placeholder. Without such a resource, the line includes every related record that isn't in the trash.
:::

## Choosing the period

By default, the line has a point for each of the last 30 days. You may choose a longer step using :rust[`per`]:go[`Per`]:php[`per`] and the number of points using :rust[`last`]:go[`Last`]:php[`last`]. This line shows the last eight weeks:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/sparkline_column.rs#tables/sparkline-column/weeks]{meta='title="src/admin/resources/customers.rs" preview="An Orders per week column with three peaks for Ethan Carter and one at the end for Poppy Turner."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/sparklines.go#tables/sparkline-column/weeks]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/sparkline-column.php#tables/sparkline-column/weeks]{meta='title="app/Admin/CustomerResource.php"'}

The last point is the current week, so it may still grow. A week without orders is 0. Weeks start on Monday, and every day, week, month or year starts at midnight in the [user's time zone](../panels/languages.md#time-zones).

## Adding up a value

By default, the line counts the related records. To draw what the customers spent instead, pass the order's total to :rust[`sum`]:go[`Sum`]:php[`sum`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/sparkline_column.rs#tables/sparkline-column/sum]{meta='title="src/admin/resources/customers.rs" preview="A Spent per month column whose highest peak for Ethan Carter is the last month."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/sparklines.go#tables/sparkline-column/sum]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/sparkline-column.php#tables/sparkline-column/sum]{meta='title="app/Admin/CustomerResource.php"'}

You may use :rust[`avg`]:go[`Avg`]:php[`avg`], :rust[`min`]:go[`Min`]:php[`min`] and :rust[`max`]:go[`Max`]:php[`max`] in the same way for the average, the smallest or the largest value.

A table may only hold one trend for the same relationship and date. For example, you can't show the orders per month and the amount per month side by side.

## Changing the color

The line has the primary color. You may choose another using the :rust[`color`]:go[`Color`]:php[`color`] method:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/sparkline_column.rs#tables/sparkline-column/color]{meta='title="src/admin/resources/customers.rs" preview="An Orders per month column with green lines."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/sparklines.go#tables/sparkline-column/color]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/sparkline-column.php#tables/sparkline-column/color]{meta='title="app/Admin/CustomerResource.php"'}

## Loading the numbers from elsewhere

The numbers may live in another service, such as the visits that your analytics count. You may ask once for the whole page using :rust[`SparklineColumn::loaded`]:go[`table.NewLoadedSparklineColumn`]:php[`SparklineColumn::loaded`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/sparkline_column.rs#tables/sparkline-column/loaded]{meta='title="src/admin/resources/products.rs" preview="A Views column with a rising line for Aria Wireless Headphones and No visits yet for Pulse Sport Earbuds."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/sparklines.go#tables/sparkline-column/loaded]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/sparkline-column.php#tables/sparkline-column/loaded]{meta='title="app/Admin/ProductResource.php"'}

::include[../../php/examples/shop/docs/app/Tables/DailyViews.php#tables/sparkline-column/loaded]{meta='title="app/Admin/DailyViews.php"'}

This works like a [text column that loads its values](relationship-columns.md#textcolumnloaded). :rust[The first function returns the key of a record. The second receives every key on the page and returns a map from each key to its numbers, with the oldest first.]:go[The first function returns the key of a record. The second receives every key on the page and returns a map from each key to its numbers, with the oldest first.]:php[Your function receives every record on the page. It returns an array that holds the numbers of each record by its key, with the oldest first.]

The rows appear before the numbers arrive. :rust[If a record is missing from the map]:go[If a record is missing from the map]:php[If a record is missing from the array], its cell shows the text you pass to :rust[`placeholder`]:go[`Placeholder`]:php[`placeholder`].

Your function decides on the numbers, so methods such as :rust[`per`]:go[`Per`]:php[`per`] and :rust[`sum`]:go[`Sum`]:php[`sum`] don't apply here.

## Available methods

A sparkline column also has the [methods that columns share](columns.md), except for sorting and searching.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Related records | `SparklineColumn::trend` | `NewSparklineColumn` | `SparklineColumn::trend` | Draw related records over time. |
| Period | `per`, `last` | `Per`, `Last` | `per`, `last` | Choose the step between two points and how many to draw. |
| Value | `count`, `sum`, `avg`, `min`, `max` | `Count`, `Sum`, `Avg`, `Min`, `Max` | `sum`, `avg`, `min`, `max` | Count the records or work out a value from them. |
| Your own numbers | `SparklineColumn::loaded` | `NewLoadedSparklineColumn` | `SparklineColumn::loaded` | Load the numbers of a page in one call. |
| Color | `color` | `Color` | `color` | Choose the color of the line. |
| Missing value | `placeholder` | `Placeholder` | `placeholder` | Show text for a record without numbers. |
