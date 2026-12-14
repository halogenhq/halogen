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

`DateFilter` keeps records within a range of days or minutes, including both ends.

## Usage

Show `Order::placed_at` as a sortable date and time. In `OrderResource::table`, add a separate **Placed** filter on the same column. Users can enter either boundary alone.

::include[../../../rust/examples/shop/docs/tables-filters/src/date_filter.rs#tables/date-filter/1]{meta='title="src/admin/resources/orders.rs"'}

**Binds to:** `Timestamp`, `civil::Date`, `civil::DateTime` and their `Option` forms.

**Compiles only on:** a column satisfying the `DateTime` bound. A stock count fails that check.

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
| [Clock time](#time) | `time` | None | Accepts a time of day at either boundary. |

Use the [shared filter options](filter-basics.md) to change the label or query key.

## The span in the URL

Send the endpoints under `filter[placed_at]` with `..` between them. These queries select November, everything from November 1 onward and everything through November 30.

```text
filter[placed_at]=2026-11-01..2026-11-30
filter[placed_at]=2026-11-01..
filter[placed_at]=..2026-11-30
```

A missing separator, an invalid date or two empty ends leave the query unchanged. The filter has no default interval.

## Where a day begins

For timestamps, Halogen takes midnight in the request's time zone and includes the entire last day. The same instant can fall on different calendar days for two users. Civil dates compare directly. Civil date-times keep their stored wall times.

## Time precision

### Clock time [#time]

`DateFilter::time` accepts a date followed by `T` and a time to the minute. The following upper bound includes the last microsecond of 17:30. A date alone still includes the whole day.

```text
filter[placed_at]=2026-11-27T09:00..2026-11-27T17:30
```

Replace the **Placed** entry in the orders filter tuple with this declaration.

::include[../../../rust/examples/shop/docs/tables-filters/src/date_filter.rs#tables/date-filter/5]

Without `time()`, a bound containing a time is invalid. Calling it on a civil date panics during construction with ``DateFilter `…` takes no time: its column holds dates``.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.DateFilter.html#method.time)

## Testing

On an orders resource with the placement filter, pass the range string to `filter`. This test creates an order at `2026-11-20T15:00:00Z` and expects one November match and none from December onward.

::include[../../../rust/examples/shop/docs/tables-filters/tests/samples/date_filter.rs#tables/date-filter/6]{meta='title="tests/orders.rs"'}

Those counts assume no other matching orders. On a populated list, check the specific order numbers. Also test the last included minute in a fixed user time zone. [Test tables](../testing/tables.md) covers record assertions.

## See also

- How-to: [Lay out filters](filter-layout.md)
- Reference: [Filter basics](filter-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
