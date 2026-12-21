---
title: Summarize columns
description: Add sums, averages, counts, ranges and aggregates of your own to a column, and each icon's count, for the page, all matching records, each group and a table widget.
type: how-to
related:
  - tables/grouping
  - tables/text-column
  - tables/icon-column
  - testing/tables
prerequisites:
  - tables
filament: Summarizer
---

Show the revenue and average order value for a page and for the whole filtered [orders list](index.md). The footer writes them with the same dollar formatting as the cells.

## Add a summary to a column

Import `Sum` and `Average` from `halogen::table`. In the resource's `table` method, pass both to `TextColumn::summarize` on `Order::total`.

::include[../../../rust/examples/shop/docs/tables/src/summaries.rs#tables/summaries/1]{meta='title="src/admin/resources/orders.rs"'}

`summarize` takes one summary or a tuple of up to four, and another call appends to them. A column holds each kind once, and each custom summary's name once: a second `Sum` fails boot with ``the `total` column summarizes its values with two sum summaries``.

## Pick the summaries

| Summary | Computes | Takes |
|---|---|---|
| `Sum` | The sum of the values, `0` without any | An integer, `f32`, `f64` or `Decimal` column, or an `Option` of one |
| `Average` | The average of the values that aren't empty | The same numeric columns as `Sum` |
| `Count` | How many records have a value | Any column |
| `Range` | The smallest and the largest value | A numeric column, `String`, `Timestamp`, `civil::Date` or `civil::DateTime`, or an `Option` of one |
| `CustomSummary::<T>` | What an aggregate of your own gives | Any column |

`Range` on `placed_at` shows the first and last placement dates. `Count` on the optional `shipped_at` counts the orders with a shipment time, and the label **Shipped** says what the number means.

::include[../../../rust/examples/shop/docs/tables/src/summaries.rs#tables/summaries/2]{meta='title="src/admin/resources/orders.rs"'}

Rust checks a summary against the column's value type. `Order::number` is a `String`: a range can compare its values, but summing them fails to compile.

::include[../../../rust/examples/shop/tests/compile_fail/tables/summaries/pick_summaries_2.rs#tables/summaries/3]{lang="rust,compile_fail"}

## Count each icon

An [`IconColumn`](icon-column.md) takes one `Count` through its own `summarize`. `Count::icons` counts the records of each value that the column draws an icon for, and shows each icon beside its count in place of the total. The packers see how many orders to gift wrap and how many ship plain:

::include[../../../rust/examples/shop/docs/tables/src/summaries.rs#tables/summaries/count-icons]{meta='title="src/admin/resources/orders.rs"'}

A boolean column counts `true` and then `false`, and any other column the values that its `icons` name, in their order. Each icon takes its value's label as its name, which shows on hover and focus. A column whose `icon_with` gives each record its own icon can't tell its records apart by value, so `Count::icons` beside `icon_with` fails boot with ``the `gift_wrap` column counts its icons, which `icon_with` gives each record``. `Count::icons` on a `TextColumn` fails boot too.

## Write a summary of your own

`CustomSummary::<T>::new(name, aggregate)` shows what `aggregate`, an expression over the model's columns, gives over the records that the row covers, read as a `T`. Under **Customer**, `CustomSummary::<i64>::new("customers", Order::customer_id.count_distinct())` counts the customers who placed the orders. The aggregate joins the query that reads the column's other summaries, for the page, all the matching orders and each group, so it costs no query of its own.

`name` is a lowercase identifier, such as `customers`, under which the list's summaries carry the value in `custom`. The summary's label is what the panel's catalog calls the name, or else the name in sentence case, unless `label` gives another. `T` is a number, `String`, `Timestamp`, `civil::Date` or `civil::DateTime`, or an `Option` of one. A number or a moment shows as the column writes its values, text as it is, and the aggregate of no records as **None**.

A [custom source](custom-data.md) and a table that [searches in the browser](client-side.md) have no query to run the aggregate on, so a custom summary there fails boot.

## Label a summary and pin its locale

`Sum::label` heads the result **Revenue**. `locale("en-US")` fixes that summary's formatting even when the page or the column uses another locale. The tag is BCP 47, and an invalid one such as `vi_VN` fails boot.

::include[../../../rust/examples/shop/docs/tables/src/summaries.rs#tables/summaries/4]

## How the values are counted

The server reads all the aggregates of the visible page in one query and those of all its groups, by value, by related record or by day, in another, and sends both with the rows. It sums every match in a request of its own, so a slow total never holds the rows or the tabs' counts back. A sum keeps the column's numeric type. Integer sums above the safe numeric range travel as text, and decimal sums travel as text to keep every digit.

Integer and floating-point averages return a float. For a `Decimal` average, Halogen divides the exact sum by the count and rounds to the sum's scale, with a tie away from zero as Laravel and the databases round it. `10.00` and `10.25` average to `10.13`, and `10.00`, `10.00` and `10.01` to `10.00`. On SQLite the stored values decide the scale.

`Count` skips nulls. With no values, sums and counts show zero, and averages and ranges show **None**.

## Summaries of the page and of all records

**All orders** covers every order in scope that matches the search, filters and tab. Its values load after the rows, and placeholders hold their room until they arrive. Another page, sort or group keeps them, and a search, a filter or a tab loads them again.

When numbered or simple pagination has other pages, **This page** appears above it for the visible page. Cursor and infinite lists show only the overall result.

On a narrow screen, where the list shows each order as a card, the same summaries follow the cards. A card has no column header above it, so a summary that keeps its kind's word takes its column's label too, as **Total (Average)**, while **Revenue** reads as it is.

A [relation manager](../../resources/relation-managers.md) summarizes the owner's related records and sends the summaries with its rows. A [table widget](../../widgets/dashboards.md#table-widgets) does the same over the records that it keeps: its query, search, filters and tab, those past its `limit` too, with **This page** when it has other numbered or simple pages.

A table that [searches in the browser](client-side.md) sums up the records that its search leaves, in the browser, as the server would: **All orders** while the list holds every match, and **This page** alone when its records come in several batches.

## Summaries of each group

[Group the orders](grouping.md) to see a summary below each group's rows. It covers every match in that group across pages, so a day of **Day placed** that runs onto the next page counts that page's orders too. A day holds the orders from its first moment to its last in the [request's time zone](../../panels/languages.md#time-zones), and a `civil::Date` column's day is its date. Collapsing the group hides its summary too.

## Who sees a summary

When `visible_for` withholds a column, Halogen skips its aggregates for that user. A table over a [custom source](custom-data.md) or a [record store](../../resources/record-stores.md) adds up the rows that the source returns, since the source computes no aggregate: every match while the page holds them all, else **This page** alone.

## Testing

Open the list with a search, filters or a group as in [Test tables](../testing/tables.md). `pageSummaries.total.sum` holds the revenue of the current page, and is `null` on a list with one page. The filtered revenue is a deferred prop: call `reload_only(&["allSummaries"])` on the page and check `allSummaries.total.sum`, or `allSummaries.customer_id.custom.customers` for a custom summary. A grouped list carries each group's summaries in its entry of `groups`.

## See also

- How-to: [Group rows](grouping.md)
- Reference: [TextColumn](text-column.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)
