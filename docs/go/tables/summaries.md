---
title: Summarize columns
description: Show sums, averages, counts, ranges and aggregates of your own, and each icon's count, for the current page, all matching records, each group and a table widget.
type: how-to
related:
  - tables/grouping
  - tables/icon-column
  - tables/filter-basics
  - testing/tables
prerequisites:
  - tables
filament: Summarizer
---

Show the warehouse how many units to pick and the average quantity on an order line. Halogen calculates both over the records that the user can list.

## Add a summary to a column

Pass one or more summaries to `Summarize` on a `TextColumn`, here in the order items resource's table function.

::include[../../../go/examples/shop/docs/tables/summaries/admin/orders.go#tables/summaries/1]{meta='title="admin/order_items.go"'}

The footer shows **Sum** and **Average** under **Quantity**. A second call to `Summarize` adds to the first. A column holds each kind once, and each custom summary's name once. The summed field is a stored field of the table's model.

## Pick the summaries

| Constructor | Result | Field |
|---|---|---|
| `table.NewSum()` | Total of the values | Integer or floating point |
| `table.NewAverage()` | Mean of the values present | Integer or floating point |
| `table.NewCount()` | Number of rows with a value | Any stored column |
| `table.NewRange()` | Smallest and largest values | Number, text, date or timestamp |
| `table.NewCustomSummary[T](name, aggregate)` | What an aggregate of your own gives | Any stored column |

A nullable field can be a pointer. On the orders list, a count of the shipment timestamps tells how many orders have shipped, and a range on the placement dates shows the period that the orders cover.

::include[../../../go/examples/shop/docs/tables/summaries/admin/orders.go#tables/summaries/2]{meta='title="admin/orders.go"'}

A sum takes a number. Shop's order total is a `numeric.Decimal`, which the numeric summaries don't accept, and its order number is text. A sum of that number in the first column fails boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the table's column 1: the number column, whose type is string, holds no number, which its sum summary needs
```

## Count each icon

An [`IconColumn`](icon-column.md) takes one `table.NewCount()` through its own `Summarize`. The count's `Icons` counts the records of each value that the column draws an icon for, and shows each icon beside its count in place of the total. The packers see how many orders to gift wrap and how many ship plain:

::include[../../../go/examples/shop/docs/tables/summaries/admin/orders.go#tables/summaries/count-icons]{meta='title="admin/orders.go"'}

A `Boolean` column counts `true` and then `false`, and any other column the values that its `Icons` name, in their order. Each icon takes its value's label as its name, which shows on hover and focus. A column whose `IconFunc` gives each record its own icon can't tell its records apart by value, and the panel fails to boot:

```text
the gift_wrap column counts its icons, which IconFunc gives each record: name each value's icon with Icons
```

`Icons` on a `TextColumn`'s count fails boot too, as does a count of a column that holds a list.

## Write a summary of your own

`table.NewCustomSummary[T](name, aggregate)` shows what `aggregate`, SQL over the columns of the records that the row covers, gives over them, read as a `T`. Under **Customer**, `table.NewCustomSummary[int64]("customers", db.Raw("count(distinct customer_id)"))` counts the customers who placed the orders. The aggregate joins the query that reads the column's other summaries, for the page, all the matching orders and each group, so it costs no query of its own.

`name` is a lowercase identifier, such as `customers`, under which the list's summaries carry the value in `custom`. The summary's label is what the panel's catalog calls the name, or else the name in words, unless `Label` gives another. `T` is a number, text, `time.Time` or `date.Date`. A number or a moment shows as the column writes its values, text as it is, and the aggregate of no records as **None**.

A [custom source](custom-data.md) and a table that [searches in the browser](client-side.md) have no query to run the aggregate on, so a custom summary there fails boot.

## Label a summary and pin its locale

`Label` tells the reader what the value measures. `Locale` fixes the formatting of this summary even when users choose other locales. The panel checks the BCP 47 language tag at boot.

::include[../../../go/examples/shop/docs/tables/summaries/admin/orders.go#tables/summaries/4]{meta='title="admin/order_items.go"'}

## How the values are counted

Halogen reads all the aggregates of the rows in view in one query and those of all their groups, by value, by related record or by day, in another, and sends both with the rows. It sums every match in a request of its own, so a slow total never holds the rows or the tabs' counts back. Null values count in none of them. With no values, count and sum return zero, and the average and the ends of a range are null.

An integer sum outside the safe integer range of a JavaScript number travels as text. Floating-point sums and averages travel as numbers. A range keeps the column's value type at both ends.

## Summaries of the page and of all records

The last footer row covers every match after the resource scope, [filters](filter-basics.md), search and [tab](tabs.md) apply. Its values load after the rows, and placeholders hold their room until they arrive. Another page, sort or group keeps them, and a search, a filter or a tab loads them again.

If a numbered or simple paginator has another page, **This page** shows the aggregates of the rows in view above that row. Cursor pagination shows the totals of all matches alone.

On a narrow screen, where the list shows each order as a card, the same summaries follow the cards. A card has no column header above it, so a summary that keeps its kind's word takes its column's label too, as **Quantity (Average)**, while a labelled one reads as it is.

A [relation manager](../../resources/relation-managers.md) summarizes the owner's related records and sends the summaries with its rows. A [table widget](../../widgets/dashboards.md#table-widgets) does the same over the records that it keeps: its query, search, filters and tab, those past its `Limit` too, with **This page** when it has other numbered or simple pages.

A table that [searches in the browser](client-side.md) sums up the records that its search leaves, in the browser, as the server would: the last row while the list holds every match, and **This page** alone when its records come in several batches.

## Summaries of each group

[Group the orders](grouping.md) by status and count their numbers. The row under **Pending** counts every matching pending order, even when the page ends partway through the group. A group by day sums up its day the same way: it holds the orders from the day's first moment to its last in the [request's time zone](../../panels/languages.md#time-zones), and a `date.Date` field's day is its date. Collapsing the group hides its summary too.

## Who sees a summary

A summary follows its column's visibility. If `VisibleFor` withholds a column, Halogen leaves its aggregates out of the response for that user. A table over a [custom source](custom-data.md) or a [record store](../../resources/record-stores.md) adds up the rows that the source returns, since the source computes no aggregate: every match while the page holds them all, else **This page** alone.

## Testing

Read the page with the filter that the team uses. The summaries of every match are a deferred prop: on Shop's orders list, call `ReloadOnly("allSummaries")` on the response and compare `allSummaries.number.count` with the total that passes the filter, or read `allSummaries.customer_id.custom.customers` for a custom summary. On a list with several pages, compare `pageSummaries.number.count` in the first response with the number of rows in view. For `?group=status`, check the first group's title and `groups.0.summaries.number.count` together.

## See also

- How-to: [Group rows](grouping.md)
- Reference: [IconColumn](icon-column.md)
- Reference: [Filter basics](filter-basics.md)
- Testing: [Test tables](../testing/tables.md)
