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

Show totals and ranges for the current page, all matching orders and each displayed group.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md).

## Add a summary to a column

Attach summarizers with `summarize` on the column. Server aggregate queries use the resource scope together with the list’s search, filters and tab. Footer labels distinguish the page from all matching records.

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

## Pick the summaries

Use `Sum::new()` for numeric totals, `Average::new()` for a numeric mean excluding empty values, `Count::new()` for record counts and `Range::new()` for low and high values. Sum and average require numeric types, including nullable numbers. A range also accepts dates and text.

```rust,ignore
TextColumn::new(Order::placed_at).date().summarize([Range::new()])
```

## Summarize each group

A grouped table adds summaries for each group. Keep scope labels visible so users can distinguish a group’s figure from the page total.

## Who sees a summary

Summary access follows the column. A denied column contributes no summary values or aggregate queries. The HTTP API and AI `list-records` tool use the same authorized scopes.

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
