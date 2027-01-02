---
title: Summaries
description: Show totals, averages, counts and ranges below the columns of a table.
---

## Introduction

A summary shows a result below a column, such as a total. You may add one using the column's :rust[`summarize`]:go[`Summarize`]:php[`summarize`] method:

::include[../../rust/examples/shop/docs/tables/src/grouping/summaries.rs#tables/grouping/summaries-1]{meta='title="src/admin/resources/products.rs" preview="Two products with 1240 and 6 in stock, above a Sum of 1,246 for This page and 1,366 for All products."'}

::include[../../go/examples/shop/docs/tables/grouping/summaries/admin/resource.go#tables/grouping/summaries-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Tables/Summaries/ProductResource.php#tables/grouping/summaries-1]{meta='title="app/Admin/ProductResource.php"'}

The first row covers the page your team is looking at. The second covers every record that matches the search, the filters and the current tab. If all the records fit on one page, only the second row appears.

When the table is [grouped](grouping.md), each group gets its own summary too. If a policy hides a column from a user, its summary is hidden as well.

## Showing a sum or an average

To add up the values, use :rust[`Sum`]:go[`NewSum`]:php[`Sum`]. To find their average, use :rust[`Average`]:go[`NewAverage`]:php[`Average`]. You may pass both together:

::include[../../rust/examples/shop/docs/tables/src/grouping/summaries.rs#tables/summaries/average]{meta='title="src/admin/resources/products.rs" preview="Two products above a Sum of 1,246 and an Average of 623 for This page, then 1,366 and 455.33 for All products."'}

::include[../../go/examples/shop/docs/tables/grouping/summaries/admin/orders.go#tables/summaries/average]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/summaries.php#tables/summaries/average]{meta='title="app/Admin/ProductResource.php"'}

The average leaves out records without a value.

Both need a number. :rust[If you add up a column that holds text, your code doesn't compile:]:go[If the column holds text, the panel won't start.]:php[If the column holds text, the panel won't start.]

:::rust
::include[../../rust/examples/shop/tests/compile_fail/tables/grouping/pick_summaries_2.rs#tables/grouping/summaries-3]{lang="rust,compile_fail"}

The compiler reports:

```text
error[E0277]: a stat or a trend can't add up a column of type `String`
```
:::

Amounts in several currencies don't add up either. If a column shows [each record's own currency](text-column.md#text-formatting), the panel won't start with a sum, an average or a range on it. Summarize a column that holds the amounts in one currency instead, or [write your own summary](#writing-your-own-summary).

On a decimal column, such as a price, both are exact. The average has as many decimals as the prices, so 10.10 and 10.15 average 10.13.

## Showing a range or a count

To show the lowest and the highest value, use :rust[`Range`]:go[`NewRange`]:php[`Range`]. To show how many records have a value, use :rust[`Count`]:go[`NewCount`]:php[`Count`]. Here, the count tells your team how many orders have shipped:

::include[../../rust/examples/shop/docs/tables/src/grouping/summaries.rs#tables/grouping/summaries-2]{meta='title="src/admin/resources/orders.rs" preview="Two orders above their range, Nov 14, 2026 to Nov 20, 2026, and a Count of 1 shipped order."'}

::include[../../go/examples/shop/docs/tables/grouping/summaries/admin/orders.go#tables/grouping/summaries-2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/summaries.php#tables/grouping/summaries-2]{meta='title="app/Admin/OrderResource.php"'}

A range works on numbers, dates and text.

## Summarizing inputs and bars

A [text input column](editable-columns.md#text-input-column) and a [progress column](progress-column.md) take the same summaries as a text column. Here, your team corrects the stock in the list and sees the total below it:

::include[../../rust/examples/shop/docs/tables/src/grouping/summaries.rs#tables/summaries/inputs]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/grouping/summaries/admin/orders.go#tables/summaries/inputs]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/summaries.php#tables/summaries/inputs]{meta='title="app/Admin/ProductResource.php"'}

The total changes once the cell is saved. On a progress column, the summaries cover the values, not the maximums.

## Counting each icon

On an [icon column](icon-column.md), a count may show how many records have each icon. Add the :rust[`icons`]:go[`Icons`]:php[`icons`] method:

::include[../../rust/examples/shop/docs/tables/src/grouping/summaries.rs#tables/grouping/summaries-count-icons]{meta='title="src/admin/resources/orders.rs" preview="A Gift wrap column with a count beside each icon: one gift wrapped and one plain on this page, one and two in all."'}

::include[../../go/examples/shop/docs/tables/grouping/summaries/admin/orders.go#tables/grouping/summaries-count-icons]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/summaries.php#tables/grouping/summaries-count-icons]{meta='title="app/Admin/OrderResource.php"'}

The column must list its icons by value, as this one does. If a function picks the icon for each record, the database can't count them.

An icon column takes one count and no other summary.

## Writing your own summary

You may show another result from the database, such as the number of different countries you ship to. Give :rust[`CustomSummary::new`]:go[`table.NewCustomSummary`]:php[`CustomSummary::make`] a name and the calculation:

::include[../../rust/examples/shop/docs/tables/src/grouping/summaries.rs#tables/summaries/custom]{meta='title="src/admin/resources/orders.rs" preview="Orders to the United States and the United Kingdom above Countries, with 2 for This page and 3 for All orders."'}

::include[../../go/examples/shop/docs/tables/grouping/summaries/admin/orders.go#tables/summaries/custom]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/summaries.php#tables/summaries/custom]{meta='title="app/Admin/OrderResource.php"'}

:::rust
The type in brackets is the type of the result. A count is a whole number, so this one uses `i64`.
:::

:::go
The type in brackets is the type of the result. A count is a whole number, so this one uses `int64`.
:::

:::php
The result takes the format of its column. If the column shows money or a date and your result is something else, add the `plain` method.
:::

Your calculation runs in the same query as the other summaries.

The name starts with a lowercase letter and may also hold digits and underscores. If you don't set a label, Halogen makes one from the name.

This needs a table that reads from a model. A table with [custom data](custom-data.md) can't use it.

## Changing the label and number format

You may rename a summary using :rust[`label`]:go[`Label`]:php[`label`]. Numbers follow the panel's language, unless you pass a language tag such as `de-DE` to :rust[`locale`]:go[`Locale`]:php[`locale`]:

::include[../../rust/examples/shop/docs/tables/src/grouping/summaries.rs#tables/grouping/summaries-4]{meta='title="src/admin/resources/products.rs" preview="A Stock column with its sum labelled Units, written as 1.246 and 1.366."'}

::include[../../go/examples/shop/docs/tables/grouping/summaries/admin/orders.go#tables/grouping/summaries-4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/summaries.php#tables/grouping/summaries-4]{meta='title="app/Admin/ProductResource.php"'}

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Summaries | `summarize` | `Summarize` | `summarize` | Add one or more summaries to a column. |
| Total | `Sum` | `NewSum` | `Sum` | Add up the values. |
| Average | `Average` | `NewAverage` | `Average` | Find the mean of the values. |
| Range | `Range` | `NewRange` | `Range` | Show the lowest and highest value. |
| Count | `Count` | `NewCount` | `Count` | Count the records with a value. |
| Icons | `icons` | `Icons` | `icons` | Split a count by the column's icons. |
| Your own | `CustomSummary::new` | `NewCustomSummary` | `CustomSummary::make` | Show the result of your own calculation. |
| Plain result | | | `plain` | Leave out the column's format. |
| Label | `label` | `Label` | `label` | Change the text above the result. |
| Format | `locale` | `Locale` | `locale` | Choose the language for numbers and dates. |
