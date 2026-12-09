---
title: Summarize columns
description: Show a column's sum, average, count or range under a list, for the page, every matching record and each group, computed on the server.
type: how-to
related:
  - tables/grouping
  - tables/text-column
  - tables/column-basics
  - testing/tables
prerequisites:
  - tables
filament: Summarizer
roadmap: [P26]
---

Close the orders list with the revenue and the average order of what it shows, for the page in view and for every order that matches the search and filters.

Before you start: a resource with a table, as in [Tables](index.md).

## Add a summary to a column

`summarize` on a column lists its summaries, which show in a footer row under the table:

```rust,ignore
use halogen::table::{Average, Sum, Table, TextColumn};

fn table(table: Table<Order>) -> Table<Order> {
    table.columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::total)
            .money("USD")
            .summarize([Sum::new(), Average::new()]),
    ))
}
```

The footer shows two rows: one for the page in view, and one for every record that the list matches, under its search, its filters, its tab and the resource's query scope. The server computes both with aggregate queries over the list's own query, so the figures never come from the rows the browser happens to hold.

## Pick the summaries

| Summary | On | Shows |
|---|---|---|
| `Sum::new()` | A number | The total of the column's values |
| `Average::new()` | A number | Their mean, without the empty values |
| `Count::new()` | Any column | How many records the scope holds |
| `Range::new()` | A number, a date or text | The lowest and the highest value |

`Sum` and `Average` compile only on a number column: an integer, a float or a `Decimal`, or an `Option` of one.

A date range sums up when the orders on a page were placed:

```rust,ignore
TextColumn::new(Order::placed_at).date().summarize([Range::new()])
```

## Summarize each group

In a [grouped](grouping.md) list, each group closes with its own summaries under its records, so the orders grouped by day each show that day's revenue. Each figure names its scope, the page, every matching record or the group, and the server computes it over that scope alone.

## Who sees a summary

A summary belongs to its column. A column that [`visible_when`](column-basics.md#visible_when) hides from a user is gone with its summaries: the server never computes them for that user. The same figures, with the same scopes, are what an AI client's `list-records` tool and the [HTTP API](../ai-and-apis/http-api.md)'s list return for the same query, and only to the users who see the column.

## See also

- Guide: [Group rows](grouping.md)
- Reference: [`TextColumn`](text-column.md)
- Reference: [Column basics](column-basics.md)
- Testing: [Test tables](../testing/tables.md)
