---
title: DateFilter
description: Filter date and instant columns by inclusive ranges of days or of minutes in the request's time zone.
type: reference
related:
  - tables/filter-basics
  - tables/query-builder
  - panels/languages
  - testing/tables
prerequisites:
  - tables
filament: DateFilter
---

`DateFilter` keeps the records whose date or instant column falls in an inclusive range.

## Usage

Filter the orders list by the days the orders were placed on. Either end of the range may stay open.

::include[../../../go/examples/shop/docs/tables/date-filter/admin/orders.go#tables/date-filter/1]{meta='title="admin/orders.go"'}

**Binds to:** a `time.Time` or a `date.Date` field, or a pointer to one for a nullable column. `Time` needs a `time.Time` column.

**Checked at boot:** the column's type, and `Time` on a column of dates.

<details>
<summary>A <code>DateFilter</code> on a number column</summary>

`laravel.New` returns, for Shop's products with a date filter on their stock:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the stock date filter keeps its column, whose type int is neither a time.Time nor a date.Date
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Clock time](#time) | `Time` | — | Adds a time of day to each end, to the minute. |

Every filter also has `Label`, its name in words or from a catalog, `Name`, its key in `?filter[name]=` in place of its column's name, and `AlwaysVisible`, which shows it whatever the user chooses. The [table package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/table) lists these shared setters.

## The span in the URL

The filter reads `from..until` under its name, and either end may be empty. A date that doesn't parse, a value without the `..` separator and two empty ends leave the query unchanged. A date filter has no default range.

```text
filter[placed_at]=2026-11-01..2026-11-30
filter[placed_at]=2026-11-01..
filter[placed_at]=..2026-11-30
```

## Where a day begins

On a `time.Time` column, a day runs from midnight to its last microsecond in the request's time zone, the one that the panel's `Timezone` or `TimezoneFunc` chose, so the range holds the whole of its last day. Two users in different zones can see the same order on different days. A `date.Date` column compares its days as they are stored, with no zone. [Configure time zones and formatting](../../panels/languages.md#time-zones) covers how the panel picks the zone.

## Time precision

### Clock time [#time]

`Time` takes a time of day to the minute at either end, after its date and a `T`. The upper end keeps the whole of its minute, to its last microsecond, and an end without a time still keeps its whole day. Without `Time`, an end with a time doesn't parse and leaves the query unchanged.

```text
filter[placed_at]=2026-11-27T09:00..2026-11-27T17:30
```

::include[../../../go/examples/shop/docs/tables/date-filter/admin/orders.go#tables/date-filter/5]{meta='title="admin/orders.go"'}

A column of dates holds no time of day, so `Time` on one stops the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its table: the birthday date filter takes no time: its column holds dates, so drop Time
```

[`DateFilter.Time` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#DateFilter.Time)

## Testing

Open the list with `filter[placed_at]=from..until`, read its table with `halogentest.ReadList` and count the records with `AssertCountTableRecords`. Test the open ends and the last day of a range in the panel's time zone, UTC in Shop. Shop's seed holds hundreds of orders, so the test searches for its order's number to count that order alone.

::include[../../../go/examples/shop/docs/tables/date-filter/tests/orders_test.go#tables/date-filter/6]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Add tabs to a list](tabs.md)
- Reference: [QueryFilter](query-filter.md)
- Reference: [TernaryFilter](ternary-filter.md)
- How-to: [Configure time zones and formatting](../../panels/languages.md#time-zones)
- Testing: [Test tables](../testing/tables.md)
