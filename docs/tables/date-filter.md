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
  - tables/filters
filament: DateFilter
---

`DateFilter` keeps records within an inclusive range of days, with optional minute precision.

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

The calendar selects both ends of a range; **From** and **Until** also accept typed dates. **Ranges** offers today, yesterday, the last 7 or 30 days, this or last month, and this year. Either end can remain open. The fields stack when space is limited.

Active chips display the chosen bounds, such as **Placed: 2026-11-01 – 2026-11-30**.

**Binds to:** `Timestamp`, `civil::Date`, `civil::DateTime`, and nullable forms.

**Compiles only on:** date-capable columns.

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

| Method | Takes | Does |
|---|---|---|
| [`time`](#time) | | Adds a time of day to each end, to the minute |

`DateFilter` also accepts the shared [filter options](filter-basics.md): `label`, `name` and `always_visible`.

## The span in the URL

The filter reads `from..until`, with an empty side for an open end. Missing separators, invalid dates and two empty ends are ignored. A date filter has no default range.

```text
filter[placed_at]=2026-11-01..2026-11-30
filter[placed_at]=2026-11-01..
filter[placed_at]=..2026-11-30
```

## Where a day begins

A timestamp range uses midnight boundaries in the request's [time zone](../panels/time-zones.md), whether supplied by the panel or user. Calendar dates compare directly; civil date-times compare stored wall times without a zone conversion.

An instant near midnight can therefore belong to different dates for users in different zones. The range follows the dates displayed to each user.

## Time precision

### `time`

Adds time inputs to minute precision. URL bounds use `T` between date and time. The lower bound includes the start of its minute and the upper bound includes its last stored microsecond. A date-only bound still includes the whole day.

Timestamp inputs use the request time zone; civil date-times use wall time. `time()` on a calendar date panics with "DateFilter `…` takes no time: its column holds dates". Without `time()`, bounds containing times are invalid.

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

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.DateFilter.html#method.time)

## Testing

Pass a textual range through `filter`. For boundary tests, set a user time zone as described in [Time zones and formatting](../panels/time-zones.md). [Test tables](../testing/tables.md) covers query assertions.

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

- Reference: [Filter basics](filter-basics.md)
- Reference: [`QueryBuilder`](query-builder.md), whose date constraints read days the same way
- How-to: [Time zones and formatting](../panels/time-zones.md)
- Testing: [Test tables](../testing/tables.md)
- [`DateFilter` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.DateFilter.html)
