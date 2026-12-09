---
title: DateFilter
description: A table filter that keeps the records whose date falls in a span of days, or of minutes, in the panel's or the user's time zone.
type: reference
related:
  - tables/filter-basics
  - tables/query-builder
  - panels/time-zones
  - testing/tables
prerequisites:
  - tables/filters
filament: DateFilter
---

`DateFilter` is a table filter that asks for a span of days and keeps the records inside it, its first and last days included.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{DateFilter, Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number).searchable(),
                TextColumn::new(Order::placed_at).date_time().sortable(),
            ))
            .filters((DateFilter::new(Order::placed_at).label("Placed"),))
    }
}
# fn main() {}
```

At the end of a month, an admin lists the month's orders. One calendar picks both ends of the span, and its **From** and **Until** fields take them typed. Beside the calendar, its **Ranges** offer today, yesterday, the last 7 days, the last 30 days, this month, last month and this year. Either end may stay open, for everything since a day or everything until one. The two fields sit side by side when the filter has the room, and one above the other when it doesn't.

The chip says the span: "Placed from 2026-11-01", "Placed until 2026-11-30", or "Placed: 2026-11-01 – 2026-11-30".

**Binds to:** `Timestamp`, `civil::Date`, `civil::DateTime`, or an `Option` of one.

**Compiles only on those columns.**

<details>
<summary>A <code>DateFilter</code> on a number column</summary>

```text
error[E0277]: a date component can't show a column of type `i32`
  --> src/admin/resources/products.rs:18:39
   |
18 |             .filters((DateFilter::new(Product::stock),))
   |                       --------------- ^^^^^^^^^^^^^^ this column isn't a `Timestamp`, a `Date` or a `DateTime`
   |                       |
   |                       required by a bound introduced by this call
   |
   = help: the trait `halogen::DateTime` is not implemented for `i32`
   = note: date components take a `Timestamp`, `civil::Date` or `civil::DateTime` column, or an `Option` of one
```

</details>

## The span in the URL

The URL holds the span as `from..until`, either side empty for an open end:

```text
filter[placed_at]=2026-11-01..2026-11-30
filter[placed_at]=2026-11-01..
filter[placed_at]=..2026-11-30
```

The filter ignores a value without the two dots, an end that isn't a date, and a span open at both ends. A `DateFilter` takes no `default`: a list always opens without a span.

## Where a day begins

The column decides where a day begins and ends:

- a `Timestamp` column's days run from midnight to midnight in the request's [time zone](../panels/time-zones.md), the panel's or the user's own, so the filter keeps exactly the orders that the list shows on those days, wherever the server is;
- a `civil::Date` column compares its dates with the days as they are;
- a `civil::DateTime` column keeps the wall days it stores, with no time zone applied.

In a panel that reads each user's time zone, an order placed at 23:30 in New York on 30 November is in November for a user in New York, and in December for a user in Berlin.

## Options

| Method | Takes | Does |
|---|---|---|
| [`time`](#time) | | Adds a time of day to each end, to the minute |

`DateFilter` also takes every [filter option](filter-basics.md): `label`, `name` and `always_on`.

### `time`

Puts a time of day beside each end, to the minute, for a column that holds one. The URL adds it to the day after a `T`:

```text
filter[placed_at]=2026-11-27T09:00..2026-11-27T17:30
```

The span then starts with the first moment of the first minute and closes with the last moment of the last. An end given as a day alone still spans the whole day. A `Timestamp` column takes the times in the request's time zone, and a `civil::DateTime` column takes them as wall times. On Black Friday, an admin narrows the orders to the hours of the sale:

```rust,standalone_crate
# use app::models::Order;
# use halogen::table::DateFilter;
# fn main() {
DateFilter::<Order>::new(Order::placed_at)
    .label("Placed")
    .time();
# }
```

A `civil::Date` column holds no time, so `time()` on one panics as the panel builds the table, with "DateFilter `…` takes no time: its column holds dates". A filter without `time()` treats an end with a time as invalid. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.DateFilter.html#method.time)

## Testing

`filter` takes the span as text, `from..until`, with either end left out, or with times once the filter takes them:

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn the_list_keeps_the_orders_of_a_span(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let placed_at: Timestamp = "2026-11-20T15:00:00Z".parse()?;
    create!(Order::factory() { placed_at: placed_at }).await?;

    for (span, count) in [("2026-11-01..2026-11-30", 1), ("2026-12-01..", 0)] {
        app.halogen()
            .filter(Order::placed_at, span)
            .index::<OrderResource>()
            .acting_as(&admin)
            .await
            .assert_halogen()
            .assert_count_table_records(count);
    }
    Ok(())
}
```

A test that depends on where a day begins gives the user a time zone, as [Time zones and formatting](../panels/time-zones.md) shows. [Test tables](../testing/tables.md) covers the other helpers.

## See also

- Reference: [Filter basics](filter-basics.md)
- Reference: [`QueryBuilder`](query-builder.md), whose date constraints read days the same way
- How-to: [Time zones and formatting](../panels/time-zones.md)
- Testing: [Test tables](../testing/tables.md)
- [`DateFilter` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.DateFilter.html)
