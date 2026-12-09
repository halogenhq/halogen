---
title: Summarize columns
description: Add sums, averages, counts and ranges for a table page, its matching records and its groups.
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

Show revenue, average order value and other aggregates beneath the orders list, for both the visible page and the matching records.

Before you start: declare a resource table as described in [Tables](index.md).

## Add a summary to a column

Attach the summaries with `summarize`:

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

The footer distinguishes the page from all matching records. Server aggregate queries compute each scope using the list's search, filters, tab and resource query scope.

## Pick the summaries

| Summary | On | Shows |
|---|---|---|
| `Sum::new()` | A number | The total of the column's values |
| `Average::new()` | A number | Their mean, without the empty values |
| `Count::new()` | Any column | How many records the scope holds |
| `Range::new()` | A number, a date or text | The lowest and the highest value |

`Sum` and `Average` require an integer, float or `Decimal`, including nullable numbers. Use a range to show the placement dates covered by a page:

```rust,ignore
TextColumn::new(Order::placed_at).date().summarize([Range::new()])
```

## Summarize each group

A [grouped](grouping.md) table also displays summaries beneath each group's records. Scope labels distinguish group, page and matching-record figures.

## Who sees a summary

A summary follows its column's visibility. When [`visible_when`](column-basics.md#visible_when) withholds the column, the server omits its summaries and their queries. The AI client's `list-records` tool and the [HTTP API](../ai-and-apis/http-api.md) return the same authorized figures for the same scopes.

## See also

- Guide: [Group rows](grouping.md)
- Reference: [`TextColumn`](text-column.md)
- Reference: [Column basics](column-basics.md)
- Testing: [Test tables](../testing/tables.md)
