---
title: Summarize columns
description: Add sums, averages, counts and ranges of a column for the page, for all matching records and for each group.
type: how-to
related:
  - tables/grouping
  - tables/text-column
  - tables/column-basics
  - testing/tables
prerequisites:
  - tables
filament: Summarizer
---

A column's summaries show in the table's footer: the order totals of the page in view, and of every order that the search, filters and tab keep. A grouped list also shows each group's summaries under its rows.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md).

## Add a summary to a column

Call `summarize` on a `TextColumn` with one summary, or a tuple of up to four of different kinds. The footer writes each value as the column writes its cells, here as an amount of US dollars, under the summary's kind, such as **Sum** and **Average**.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::table::{Average, Sum, Table, TextColumn};

use crate::models::Order;

fn table(table: Table<Order>) -> Table<Order> {
    table.columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::total)
            .money("USD")
            .summarize((Sum::new(), Average::new())),
    ))
}
# fn main() {}
```

`summarize` takes the column's value type, so a summary that the type can't have doesn't compile. Call it again to add more summaries to the same column. A column that summarizes its values twice the same way, as with two `Sum`s, stops the panel at boot with `` the `total` column summarizes its values with two sum summaries ``.

## Pick the summaries

| Summary | Computes | Takes |
|---|---|---|
| `Sum` | The sum of the values, `0` without any | An integer, `f32`, `f64` or `Decimal` column, or an `Option` of one |
| `Average` | The average of the values that aren't empty | The same numeric columns as `Sum` |
| `Count` | How many records have a value | Any column |
| `Range` | The smallest and the largest value | A numeric column, `String`, `Timestamp`, `civil::Date` or `civil::DateTime`, or an `Option` of one |

A range writes its two values as the column does, so a date column shows two dates. Count the records that have a value of a nullable column to show how many orders shipped:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::table::{Count, Range, Table, TextColumn};

use crate::models::Order;

fn table(table: Table<Order>) -> Table<Order> {
    table.columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::placed_at).date().summarize(Range::new()),
        TextColumn::new(Order::shipped_at)
            .date()
            .summarize(Count::new().label("Shipped")),
    ))
}
# fn main() {}
```

A sum, an average or a range of text doesn't compile:

```rust,compile_fail,standalone_crate
# use app::*;
use halogen::table::{Sum, TextColumn};

use crate::models::Order;

fn main() {
    let _ = TextColumn::new(Order::number).summarize(Sum::new());
}
```

## Label a summary and pin its locale

`label` heads the value with your words rather than the kind's. `locale` writes the value in a BCP 47 locale, such as `"vi-VN"`, whatever the column's or the page's formatting locale. A locale that isn't a language tag, such as `"vi_VN"`, stops the panel at boot.

```rust,standalone_crate
# use app::*;
use halogen::table::{Sum, TextColumn};

use crate::models::Order;

fn main() {
    let _ = TextColumn::new(Order::total)
        .money("USD")
        .summarize(Sum::new().label("Revenue").locale("en-US"));
}
```

## How the values are counted

Each summary is one aggregate in a single query over the records, rather than a sum of the rows that the browser holds:

- A sum keeps the column's kind of number. An integer sum arrives as a number up to 2^53, and as text past it. A `Decimal` sum arrives as text and keeps every digit.
- An average of an integer or float column is a float. An average of a `Decimal` column divides the exact sum by the count in `Decimal`, and rounds half-even to the sum's scale: `10.00`, `10.00` and `10.01` average to `10.00`. On SQLite the scale is that of the stored values, which SQLite keeps without the column's declared scale.
- A count counts the records whose value isn't empty.
- A summary over no values reads **None**, but a sum and a count, which are `0`.

## Summaries of the page and of all records

The footer's last row, **All orders** for the orders list, summarizes every record that the resource's query scope, the search, the filters and the tab keep. A list with other pages adds a **This page** row above it for the records in view. A list that loads its records as it scrolls, with cursor or infinite pagination, has one footer row, over all the records.

A table widget shows no summaries, even when it reuses the resource's table. A [relation manager](../resources/relation-managers.md) shows them over the owner's related records.

## Summaries of each group

When the user [groups the list](grouping.md) by a column's value, a row under each group's records summarizes all of that group's matching records, including those on other pages, headed by the group's title. A collapsed group hides its row of summaries with its records. A group by day carries no summaries.

## Who sees a summary

A summary follows its column. A column that `visible_for` withholds from the user is neither shown nor summarized for them, so its values reach no one who may not see them. A table over [data from another source](custom-data.md) has no query to aggregate: a column of it that summarizes its values stops the panel at boot.

## Testing

A feature test reads the summaries from the list page's `summaries` prop: `summaries.all` holds every matching record's values by column and then by kind, as in `equals("summaries.all.total.sum", "1250.00")`, and `summaries.page` the page's. A grouped list carries each group's values in its entry of `groups`. [Test tables](../testing/tables.md) shows how to open the list with a search, filters and a group.

## See also

- How-to: [Group rows](grouping.md)
- Reference: [TextColumn](text-column.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
