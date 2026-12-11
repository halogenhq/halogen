---
title: DateFilter
description: Filter date and timestamp columns by inclusive day ranges or minute ranges in the request time zone.
type: reference
related:
  - tables/filter-basics
  - tables/query-builder
  - panels/time-zones
  - testing/tables
prerequisites:
  - tables
filament: DateFilter
---

`DateFilter` restricts a date-capable column to an inclusive range.

## Usage

Add a placement-date range to the orders list. Either bound may remain open.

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

**Binds to:** `Timestamp`, `civil::Date`, `civil::DateTime` and nullable equivalents. `time()` rejects a calendar-date column.

**Compiles only on:** the temporal value bound. Minute precision rejects calendar dates while building the filter.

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

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Clock time](#time) | `time` | — | Adds a time of day to each end, to the minute. |

Also use the shared [filter options](filter-basics.md).

## The span in the URL

Send `from..until` under the filter’s name. Either end may be empty. Invalid dates, missing separators and two empty bounds leave the query unchanged. Date filters have no default range.

```text
filter[placed_at]=2026-11-01..2026-11-30
filter[placed_at]=2026-11-01..
filter[placed_at]=..2026-11-30
```

## Where a day begins

Timestamp ranges use midnight in the request’s time zone, including the entire final day. A user near a zone boundary can see a different day for the same instant. Calendar dates compare directly; civil date-times use stored wall times without zone conversion.

## Time precision

### Clock time [#time]

Call `time()` to accept minute-precision bounds separated from dates by `T`. The upper bound includes its last stored microsecond; date-only bounds still include a whole day. A calendar-date column panics with `DateFilter `…` takes no time: its column holds dates`. Without this option, time-bearing bounds are invalid.

```text
filter[placed_at]=2026-11-27T09:00..2026-11-27T17:30
```

```rust,standalone_crate
# use app::models::Order;
# use halogen::table::DateFilter;
# fn main() {
DateFilter::<Order>::new(Order::placed_at)
    .label("Placed")
    .time();
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.DateFilter.html#method.time)

## Testing

Pass a `from..until` string with `filter`. Test open ends and the final boundary in a fixed user time zone. [Test tables](../testing/tables.md) covers list assertions.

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

## See also

- How-to: [Lay out filters](filter-layout.md)
- Reference: [Filter basics](filter-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
