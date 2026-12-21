---
title: Stats widgets
description: Display scoped counts, aggregates, moments, sizes and lengths of time with comparisons over a range the user picks, targets, sparklines and links.
type: reference
related:
  - widgets/write-a-widget
  - widgets/charts
  - testing/pages-and-widgets
prerequisites:
  - widgets
filament: StatsOverviewWidget
api:
  rust: halogen::widgets::StatsOverviewWidget
  go: halogenhq.dev/halogen/widgets.StatsOverview
---

:::rust
`StatsOverviewWidget` shows labelled figures side by side, such as the order count and the revenue, each in a card with an optional comparison, range picker, target, description and sparkline.
:::

:::go
`widgets.StatsOverview` shows labelled figures side by side, such as the order count and the revenue, each in a card with an optional comparison, range picker, target, description and sparkline.
:::

## Usage

This `ShopOverview` widget shows two stats over the orders that aren't cancelled. Each compares the last 30 days with the 30 before them. Revenue adds up the totals in dollars and draws the daily revenue under the figure.

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/1]{meta='title="src/admin/widgets/shop_overview.rs"'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/shop_overview.go#widgets/stats/1]{meta='title="admin/widgets/shop_overview.go"'}

:::rust
A computed stat reads in one shape. `Stat::of` takes the query, `label`, `compare_previous` and `ranges` shape the stat, and the aggregate ends the chain: `count`, `sum`, `avg`, `min` or `max`. Awaiting it runs the query and returns a `Stat`, whose setters format it, color it and link it.
:::

:::go
A widget is a type, usually an empty struct, whose `Content` method builds its content for the request, as [Write a widget](write-a-widget.md) describes. Its name on the page is the type's name in kebab case, `shop-overview`.

A computed stat reads in one shape. `widgets.NewStatAggregate` takes the query, `Label`, `ComparePrevious` and `Ranges` shape the stat, and the aggregate ends the chain: `Count`, `Sum`, `Avg`, `Min` or `Max`. It takes the request's context, runs its queries and returns a `*widgets.Stat`, whose setters format it, color it and link it.
:::

The browser writes a number, a moment, a size and a length of time in the reader's locale, and a moment in their time zone. A text shows as it is, and a missing value shows a dash.

:::rust
**Binds to:** a model's query, for a count or an aggregate, or the value that you give `Stat::new`.

**Compiles only on:** a numeric column for `sum`, `avg`, `min` and `max`: an integer, `f32`, `f64` or `Decimal`, or an `Option` of one. `compare_previous` takes a `Timestamp`, `civil::Date` or `civil::DateTime` column, or an `Option` of one.
:::

:::go
**Binds to:** a model's query, `*model.Builder[M]`, for a count or an aggregate, or the value that you give `widgets.NewStat`.

**Compiles only on:** a `widgets.Summable` column for `Sum`, `Avg`, `Min` and `Max`: one of Go's number types or a `numeric.Decimal` of `go.laravel.com/numeric`, or a pointer to one for a nullable column. `ComparePrevious` takes a `widgets.Moment` column: a `time.Time` or a `date.Date` of `go.laravel.com/date`, or a pointer to either.

<details>
<summary>Compiler rejection</summary>

`go build` refuses the overview with its revenue summed over an order's number, a `string`:

```text
string does not satisfy "halogenhq.dev/halogen/widgets".Summable (string missing in ~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64 | ~float32 | ~float64 | go.laravel.com/numeric.Decimal | *int | *int32 | *int64 | *uint | *uint32 | *uint64 | *float32 | *float64 | *go.laravel.com/numeric.Decimal)
```

</details>
:::

## Options

:::rust
| Option | Method | Takes | Does |
|---|---|---|---|
| [Cards](#cards) | `StatsOverviewWidget::new` | `Stat`s | Sets the stats and their order. |
| [Empty content](#empty-content) | `empty_state` | `EmptyState` | Replaces an overview without stats. |
| [Supplied values](#supplied-values) | `Stat::new` | A label, and a number, a text or a `Formatted` value | Shows a value that your code has. |
| [Moments, sizes and lengths of time](#formatted-values) | `Formatted::since`, `date`, `date_time`, `time`, `bytes`, `duration` | A timestamp, a count of bytes or a length of time | Writes it in the reader's locale and time zone. |
| [Counts](#counts) | `count` | Nothing | Counts the query's records. |
| [Numeric aggregates](#numeric-aggregates) | `sum`, `avg`, `min`, `max` | A numeric column | Computes a value over the column. |
| [Record scope](#record-scope) | `Stat::of`, `Context::scope` | A query | Chooses the records, those that the user may list. |
| [Labels](#labels) | `label` | `impl Into<Label>` | Replaces the aggregate's label. |
| [Period comparisons](#period-comparisons) | `compare_previous` | A date column and a number of days | Compares two adjacent periods. |
| [Ranges](#ranges) | `ranges` | The widget's `Context` and `StatRange`s | Lets the user pick the period that the stat compares. |
| [Money](#money) | `money` | An ISO 4217 code | Writes the value as an amount. |
| [Locale](#locale) | `locale` | A BCP 47 tag | Writes the number in another locale. |
| [Targets](#targets) | `target` | A number, or the text of an exact one | Fills a bar toward a goal or a limit. |
| [Icons](#icons) | `icon` | `Icon` | Adds an icon beside the label. |
| [Descriptions](#descriptions) | `description`, `description_icon` | `impl Into<Label>`, `Icon` | Adds text and its icon under the value. |
| [Values in a description](#description-values) | `description_value` | A name and a `Formatted` value | Writes a moment, a size or a length of time in the description. |
| [Sparklines](#sparklines) | `chart` | `f64`s | Draws a line under the value. |
| [Colors](#colors) | `color`, `description_color`, `chart_color` | `Color` | Colors the description and the sparkline. |
| [Target colors](#target-colors) | `thresholds`, `lower_is_better` | `(u16, Color)` pairs, nothing | Colors the target's bar by the share that it reaches. |
| [Links](#links) | `url`, `ListUrl` | A URL | Makes the card lead to a page. |

You set the widget's place, span, loading and audience as you [register it](write-a-widget.md#place-and-load-a-widget).
:::

:::go
| Option | Method | Takes | Does |
|---|---|---|---|
| [Cards](#cards) | `widgets.NewStatsOverview` | `...*widgets.Stat` | Sets the stats and their order. |
| [Empty content](#empty-content) | `EmptyState` | `*widgets.EmptyState` | Replaces an overview without stats. |
| [Supplied values](#supplied-values) | `widgets.NewStat` | A label, and a number, a text or a `widgets.Formatted` | Shows a value that your code has. |
| [Moments, sizes and lengths of time](#formatted-values) | `widgets.Since`, `Date`, `DateTime`, `Time`, `Bytes`, `Duration` | A `time.Time`, a count of bytes or a `time.Duration` | Writes it in the reader's locale and time zone. |
| [Counts](#counts) | `Count` | `ctx` | Counts the query's records. |
| [Numeric aggregates](#numeric-aggregates) | `Sum`, `Avg`, `Min`, `Max` | `ctx`, `func(m *M) *V` | Computes a value over the column. |
| [Record scope](#record-scope) | `widgets.NewStatAggregate`, `Context.Scope` | `*model.Builder[M]` | Chooses the records, those that the user may list. |
| [Labels](#labels) | `Label` | Words or an `i18n.Label` | Replaces the aggregate's label. |
| [Period comparisons](#period-comparisons) | `ComparePrevious` | `func(m *M) *T`, a number of days | Compares two adjacent periods. |
| [Ranges](#ranges) | `Ranges` | The widget's `*widgets.Context`, `...schema.StatRange` | Lets the user pick the period that the stat compares. |
| [Money](#money) | `Money` | An ISO 4217 code | Writes the value as an amount. |
| [Locale](#locale) | `Locale` | A BCP 47 tag | Writes the number in another locale. |
| [Targets](#targets) | `Target` | A number, or the text of an exact one | Fills a bar toward a goal or a limit. |
| [Icons](#icons) | `Icon` | `schema.Icon` | Adds an icon beside the label. |
| [Descriptions](#descriptions) | `Description`, `DescriptionIcon` | Words or an `i18n.Label`, `schema.Icon` | Adds text and its icon under the value. |
| [Values in a description](#description-values) | `DescriptionValue` | A name and a `widgets.Formatted` | Writes a moment, a size or a length of time in the description. |
| [Sparklines](#sparklines) | `Chart` | `...float64` | Draws a line under the value. |
| [Colors](#colors) | `Color`, `DescriptionColor`, `ChartColor` | `schema.Color` | Colors the description and the sparkline. |
| [Target colors](#target-colors) | `Thresholds`, `LowerIsBetter` | `...schema.ProgressThreshold`, nothing | Colors the target's bar by the share that it reaches. |
| [Links](#links) | `URL`, `widgets.NewListURL` | A URL, a resource | Makes the card lead to a page. |

You set the widget's place, span, loading and audience as you [register it](write-a-widget.md#place-and-load-a-widget), with the setters of the `widgets.Item` that `widgets.New` returns.
:::

## Overview content

### Cards

:::rust
`StatsOverviewWidget::new` takes the stats in the order that the user reads them, here a warehouse count and then the carrier's name. An overview spans the full grid unless its registration sets another span.
:::

:::go
`widgets.NewStatsOverview` takes the stats in the order that the user reads them, here a warehouse count and then the carrier's name. An overview spans the full grid unless its item's `ColumnSpan` sets another span.
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/2]{meta='preview="Two stat cards, Warehouses showing 2 and Carrier showing Parcelway."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/2]{meta='title="admin/widgets/stats.go"'}

:::go
[Overview API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#StatsOverview).
:::

### Empty content

:::rust
`empty_state` takes an `EmptyState`, which shows in place of an overview without stats. `EmptyState::new` takes the heading, and `description`, `icon` and `action` add the rest. Each text is words or a catalog's key, in the request's locale.

On a customer's record page, `CustomerSpend` reads the record's key and narrows the order query to that customer. `context.record_key()` gives `None` on a dashboard, where the widget returns no stats. A customer without orders gets a link to the order Create page.
:::

:::go
`EmptyState` takes a `*widgets.EmptyState`, which shows in place of an overview without stats. `widgets.NewEmptyState` takes the heading, and `Description`, `Icon` and `Action` add the rest. Each text is words or an `i18n.Label`, in the request's locale.

On a customer's record page, `CustomerSpend` reads the record's key and narrows the order query to that customer. `Context.RecordKey` gives an empty string on a dashboard, where the widget returns no stats. A customer without orders gets a link to the order Create page, which `CreateURL` gives in the panel and tenant of the request.
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/3]{meta='title="src/admin/widgets/customer_spend.rs"'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/customer_spend.go#widgets/stats/3]{meta='title="admin/widgets/customer_spend.go"'}

An overview without stats and without an `EmptyState` draws nothing. A stat whose value is zero is content. :go[[Empty-state API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#EmptyState).]

## Values

### Supplied values

:::rust
`Stat::new` takes a label and a value that your code computed elsewhere: a number, a text, or a [`Formatted`](#formatted-values) value. A `None` shows a dash.
:::

:::go
`widgets.NewStat` takes a label and a value that your code computed elsewhere: one of Go's number types, a string, or a [`widgets.Formatted`](#formatted-values) value.
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/4]{meta='preview="A stat card labelled Carrier that shows Parcelway."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/4]{meta='title="admin/widgets/stats.go"'}

:::go
An integer past 2^53 travels as text, so the browser keeps every digit. A float that is no number, such as `math.NaN()`, shows as a missing value. [Stat constructor](https://pkg.go.dev/halogenhq.dev/halogen/widgets#NewStat).
:::

### Moments, sizes and lengths of time [#formatted-values]

A :rust[`Formatted`]:go[`widgets.Formatted`] value carries how to write it. The reader's browser writes it in their locale, and a moment in their time zone, so no server words it.

:::rust
| Constructor | Takes | Shows |
|---|---|---|
| `Formatted::since` | `impl Into<Timestamp>` | How long ago, or how far ahead, as in "3 hours ago" |
| `Formatted::date`, `date_time`, `time` | `impl Into<Timestamp>` | The date, the date and time, or the time, as a `TextColumn` writes them |
| `Formatted::bytes` | `u64` | The largest unit of 1,000 that keeps it at one or more, as in "1.3 GB" |
| `Formatted::duration` | A length of time, such as a `std::time::Duration` or `31.hours()` with `laravel::time::ToSpan` imported | Its largest unit and the one below it, as in "1 day, 7 hr" |
:::

:::go
| Function | Takes | Shows |
|---|---|---|
| `widgets.Since` | `time.Time` | How long ago, or how far ahead, as in "3 hours ago" |
| `widgets.Date`, `DateTime`, `Time` | `time.Time` | The date, the date and time, or the time, as a text column writes them |
| `widgets.Bytes` | `int64` | The largest unit of 1,000 that keeps it at one or more, as in "1.3 GB" |
| `widgets.Duration` | `time.Duration` | Its largest unit and the one below it, as in "1 day, 7 hr" |
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/formatted-values]{meta='preview="Two stat cards, Product images showing 1.3 GB and Time to ship showing 1 day, 7 hr."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/formatted-values]{meta='title="admin/widgets/stats.go"'}

:::rust
`money` and `locale` format a number, so a `Formatted` value takes neither. Either one panics:

```text
the `Product images` stat's value is a moment, a size or a length of time, which `money` doesn't write: drop it
```
:::

:::go
`Money` and `Locale` format a number, so a `Formatted` value takes neither. Either one fails the overview, as an error that `Content` returns does:

```text
the Product images stat's value is a moment, a size or a length of time, which Money doesn't write: drop it
```

[Formatted API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Formatted).
:::

### Counts

:::rust
`count` counts the rows of the stat's query. Its label is the model's name in the plural, as a resource's navigation item has it by default, unless `label` sets another. This entry of the overview's array counts the customers whom the user may list.
:::

:::go
`Count` counts the rows of the stat's query. Its label is the model's name in the plural, as a resource's navigation item has it by default, unless `Label` sets another. A count of `models.Customer` is labelled **Customers**.
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/5]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/5]{meta='title="admin/widgets/stats.go"'}

:::go
[Count API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#StatAggregate.Count).
:::

### Numeric aggregates

:::rust
`sum`, `avg`, `min` and `max` take a column of the query's model, whose label is the stat's. A closure such as `let orders = || context.scope::<Order>(Order::query())` gives each stat a query of its own. These two entries of the array average the order totals and find the largest.
:::

:::go
`Sum`, `Avg`, `Min` and `Max` take the context and a column: a function that returns the pointer to a field of the model, whose label is the stat's. These two stats average the order totals and find the largest.
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/6]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/6]{meta='title="admin/widgets/stats.go"'}

A sum of no records is zero, as Laravel's `sum` is. An average, a minimum or a maximum of no records is a missing value.

:::rust
A sum, a minimum or a maximum keeps the column's kind of number. An integer travels as a JSON number, and as text past what a JavaScript number holds exactly. A `Decimal` always travels as text, which the card formats as a number with every digit kept.

The database averages an integer or a float column as a float. A `Decimal` column's average is exact: one query reads the column's sum and its count of values, and Halogen divides them as decimals. It rounds to the sum's scale, with a tie away from zero. At two decimal places, `10.00` and `10.25` average to `10.13`, and `10.00`, `10.00` and `10.01` to `10.00`. SQLite stores a decimal as an integer or a float, so there the scale is that of the stored values.
:::

:::go
A sum, a minimum or a maximum keeps the column's kind of number. An integer travels as a JSON number, and as text past 2^53. A `numeric.Decimal` always travels as text, which the card formats as a number with every digit kept.

The database averages an integer or a float column as a float. A `numeric.Decimal` column's average, such as an order's `Total`, is exact: one query reads the column's sum and its count of values, and Halogen divides them as decimals. It rounds to the sum's scale, with a tie away from zero. At two decimal places, `10.00` and `10.25` average to `10.13`, and `10.00`, `10.00` and `10.01` to `10.00`. SQLite stores a decimal as an integer or a float, so there the scale is that of the stored values.

[Aggregate API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#StatAggregate).
:::

### Record scope

:::rust
`Stat::of` takes the query whose rows the stat aggregates, and every computed stat names one. `context.scope::<M>(query)` narrows a query to the records that the user may list through `M`'s resource in the panel, which the resource's [scope](../users-and-access/authorization.md#scoping) decides. On a page of a nested resource, it keeps the records under the page's parent record. A model without a resource keeps its query.
:::

:::go
`widgets.NewStatAggregate` takes the query whose rows the stat aggregates, and every computed stat names one. `Context.Scope` narrows a query to the records that the user may list through its model's resource in the panel: its tenant's, and those its `QueryFunc` keeps. On a page of a nested resource, it keeps the records under the page's parent record. A model without a resource keeps its query.
:::

This count narrows the products to the user's scope, then keeps those out of stock.

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/7]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/7]{meta='title="admin/widgets/stats.go"'}

:::rust
A stat over `Product::query()` alone reads every row of the table, whatever the resource's scope. The query names its model, so a count needs no column to know what it counts.
:::

:::go
A stat over `model.Query[models.Product]()` alone reads every row of the table, whatever the resource's scope. [Scope API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Context.Scope).
:::

### Labels

:::rust
`label` replaces the aggregate's label, the model's or the column's, before the terminal call runs the query. It takes words or a catalog's key, in the request's locale. **Out of stock** above tells the user what the count keeps. Name the period and the unit that a figure measures.
:::

:::go
`Label` replaces the aggregate's label, the model's or the column's, before the terminal call runs its queries. It takes words or an `i18n.Label`, in the request's locale. **Out of stock** above tells the user what the count keeps. Name the period and the unit that a figure measures.

[Label API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#StatAggregate.Label).
:::

### Period comparisons

:::rust
`compare_previous` takes a date column and a number of days. The stat aggregates the records of the last days alone, up to the current moment, and runs the same aggregate over the period of the same length before them. This stat counts the customers who signed up in the last 30 days.
:::

:::go
`ComparePrevious` takes a date column and a number of days. The stat aggregates the records of the last days alone, up to the current moment, and runs the same aggregate over the period of the same length before them. This stat counts the customers who signed up in the last 30 days.
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/8]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/8]{meta='title="admin/widgets/stats.go"'}

The card shows the change under the value, as in "+12% vs the previous 30 days". Zero days count as one. A rise shows in the success color and a fall in the danger color. A previous value of zero, or none, leaves the comparison out. The direction alone doesn't say whether the result is good for the business, so word the label to make that plain.

:::rust
The comparison runs a copy of the query, so its builder is `Clone`, as laravel-rust's `Builder` is.
:::

:::go
A negative number of days makes the terminal call return an error:

```text
the New customers stat: a stat compares the last -30 days with the days before them: give ComparePrevious one day or more
```

[Comparison API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#StatAggregate.ComparePrevious).
:::

### Ranges

:::rust
`ranges` puts a picker beside a compared stat's label, from which the user picks the period that the stat covers. It takes the widget's `Context` and the ranges in the picker's order, each a `StatRange` of `halogen::widgets`.

| Range | Covers | The picker shows |
|---|---|---|
| `StatRange::days(7)` | The last 7 days | **Last 7 days** |
| `StatRange::MonthToDate` | The month so far, from midnight UTC on its first day | **Month to date** |
| `StatRange::YearToDate` | The year so far, from midnight UTC on January 1 | **Year to date** |
:::

:::go
`Ranges` puts a picker beside a compared stat's label, from which the user picks the period that the stat covers. It takes the widget's `*widgets.Context` and the ranges in the picker's order, each a `schema.StatRange`.

| Range | Covers | The picker shows |
|---|---|---|
| `schema.StatRangeDays(7)` | The last 7 days | **Last 7 days** |
| `schema.StatRangeMonthToDate` | The month so far, from midnight UTC on its first day | **Month to date** |
| `schema.StatRangeYearToDate` | The year so far, from midnight UTC on January 1 | **Year to date** |
:::

Each range ends at the current moment. This stat counts the customers of the last 7, 30 or 90 days, the month so far or the year so far.

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/ranges]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/ranges]{meta='title="admin/widgets/stats.go"'}

The stat covers the days of :rust[`compare_previous`]:go[`ComparePrevious`] until the user picks another range, so those days are one of :rust[`ranges`.]:go[the ranges.] The comparison follows the pick. A range of days compares with as many days before it. The month so far compares with the same stretch of the month before, and the card reads "+12% vs the same period last month". On March 31 that stretch ends on February's last day, and the year so far on February 29 compares with the year before up to February 28.

Picking a range reloads the widget alone, once the panel's writes have finished. The pick travels under the widget's name, as `shop-overview[range]=mtd`, so a reload keeps it, and a widget that caches its content keeps an entry for each range. The stats of one overview that offer ranges share the pick. A missing value, or one that a stat doesn't offer, reads as the stat's default. A stat with a [link](#links) stays a link around its picker.

:::rust
`StatRange::days(0)` panics. The terminal call returns an error for ranges without `compare_previous`:

```text
the `New customers` stat offers ranges of the date that `compare_previous` names: give it one
```

It returns another when `ranges` leaves out the days of `compare_previous`, here 14:

```text
the `New customers` stat covers 14d until the user picks a range, which isn't one of its `ranges`: add it to them
```
:::

:::go
The terminal call returns an error for a range that isn't one, such as `schema.StatRangeDays(0)`:

```text
the New customers stat: "0d" isn't a range: give Ranges schema.StatRangeDays of one day or more, schema.StatRangeMonthToDate or schema.StatRangeYearToDate
```

It returns another for ranges without `ComparePrevious`:

```text
the New customers stat offers ranges of the date that ComparePrevious names: give it one
```

And another when the ranges leave out the days of `ComparePrevious`, here 14:

```text
the New customers stat covers 14d until the user picks a range, which isn't one of its Ranges: add it to them
```

[Ranges API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#StatAggregate.Ranges).
:::

### Money

:::rust
`money` takes a three-letter ISO 4217 code, which it uppercases. The browser writes the amount in the page's formatting locale.
:::

:::go
`Money` takes a three-letter ISO 4217 code, which it uppercases. The browser writes the amount in the page's formatting locale.
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/9]{meta='preview="A stat card labelled Shipping, this month that shows $1,250.50."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/9]{meta='title="admin/widgets/stats.go"'}

:::rust
A code of another shape panics:

```text
the currency of the `Shipping, this month` stat is an ISO 4217 code, such as "EUR", not "dollars"
```
:::

:::go
A code of another shape fails the overview, as an error that `Content` returns does:

```text
the currency of the Shipping, this month stat: "dollars" isn't an ISO 4217 currency code of three letters, such as "VND" or "USD"
```

[Money API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Stat.Money).
:::

### Locale

:::rust
`locale` takes a BCP 47 tag, such as `vi-VN`, which writes the number in place of the page's formatting locale. The comparison keeps the page's locale. A tag of another shape, such as `vi_VN`, panics:

```text
the locale of the `Revenue` stat: "vi_VN" isn't a BCP 47 language tag, such as "vi" or "vi-VN"
```
:::

:::go
`Locale` takes a BCP 47 tag, such as `vi-VN`, which writes the number in place of the page's formatting locale. The comparison keeps the page's locale. A tag of another shape, such as `vi_VN`, fails the overview:

```text
the locale of the Revenue stat: "vi_VN" isn't a BCP 47 language tag, such as "vi" or "vi-VN"
```

[Locale API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Stat.Locale).
:::

### Targets

:::rust
`target` writes a goal or a limit beside the figure, and fills a bar toward it under both. The target takes the value's own format, so this one reads in dollars too. A computed stat sets it after the aggregate, as its other formats.
:::

:::go
`Target` writes a goal or a limit beside the figure, and fills a bar toward it under both. The target takes the value's own format, so this one reads in dollars too. A computed stat sets it after the aggregate, as its other formats.
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/targets]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/targets]{meta='title="admin/widgets/stats.go"'}

:::rust
A value above the target fills the bar, and one below zero leaves it empty. The figure stays as it is in both. A target of `None`, zero or less draws no bar, and neither does a missing value or a text that isn't a number. Assistive technology reads the bar by the stat's label, with the value and the target in words.
:::

:::go
A value above the target fills the bar, and one below zero leaves it empty. The figure stays as it is in both. A target of zero or less draws no bar, and neither does a missing value or a text that isn't a number. Assistive technology reads the bar by the stat's label, with the value and the target in words.

[Target API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Stat.Target).
:::

## Appearance

### Icons

:::rust
`icon` places an icon beside the label, here `Icon::Users` beside the customers' count.
:::

:::go
`Icon` places an icon beside the label, here `schema.IconUsers` beside the customers' count.
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/10]{meta='preview="A stat card labelled Customers with a people icon, showing 60."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/10]{meta='title="admin/widgets/stats.go"'}

:::go
[Icon API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Stat.Icon).
:::

### Descriptions

:::rust
`description` puts text under the value, such as the period that it covers. It takes words or a catalog's key, in the request's locale. `description_icon` draws an icon beside it.
:::

:::go
`Description` puts text under the value, such as the period that it covers. It takes words or an `i18n.Label`, in the request's locale. `DescriptionIcon` draws an icon beside it.
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/11]{meta='preview="A stat card labelled Returns showing 4, with Last 30 days under the figure."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/11]{meta='title="admin/widgets/stats.go"'}

:::go
[Description API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Stat.Description).
:::

### Values in a description [#description-values]

:::rust
`description_value` gives a `:name` of the description its [`Formatted`](#formatted-values) value, which the browser writes in place, as `:placed` here. A catalog's message keeps a `:name` that its own replacements don't give, so the description can come from your catalog. A `:name` without a value shows as it is.
:::

:::go
`DescriptionValue` gives a `:name` of the description its [`widgets.Formatted`](#formatted-values) value, which the browser writes in place, as `:placed` here. A catalog's message keeps a `:name` that its own replacements don't give, so the description can come from your catalog. A `:name` without a value shows as it is.
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/description-values]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/description-values]{meta='title="admin/widgets/stats.go"'}

:::go
[Description value API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Stat.DescriptionValue).
:::

### Sparklines

:::rust
`chart` takes the points of a line in order, and the card draws one from two points on. This stat counts every order that the user may list, and its line draws the counts of the last 30 days, which a [trend](charts.md#trends) gives.
:::

:::go
`Chart` takes the points of a line in order, and the card draws one from two points on. This stat counts every order that the user may list, and its line draws the counts of the last 30 days, which a [trend](charts.md#trends) gives as each bucket's `Aggregate`.
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/12]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/12]{meta='title="admin/widgets/stats.go"'}

:::go
[Sparkline API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Stat.Chart).
:::

### Colors

:::rust
`color` colors the description and the sparkline together, and a [target](#targets)'s bar. `description_color` and `chart_color` set each apart. A comparison keeps the color of its direction, and so does the sparkline of a compared figure unless `chart_color` sets one.
:::

:::go
`Color` colors the description and the sparkline together, and a [target](#targets)'s bar. `DescriptionColor` and `ChartColor` set each apart. A comparison keeps the color of its direction, and so does the sparkline of a compared figure unless `ChartColor` sets one.
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/13]{meta='preview="A stat card labelled Returns showing 4, with Up from 1 under the figure in red."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/13]{meta='title="admin/widgets/stats.go"'}

:::go
[Color API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Stat.Color).
:::

### Target colors

A target's bar is drawn in the stat's :rust[[`color`](#colors).]:go[[`Color`](#colors).] Without one, it is in the primary color, and in the success color once the value reaches the target. :rust[`thresholds`]:go[`Thresholds`] takes :rust[pairs of]:go[`table.ProgressThreshold` values, each] a share of the target, in percent, and the color from that share up, as a [progress column](../rust/tables/progress-column.md#thresholds) does.

:::rust
`lower_is_better` suits a limit rather than a goal. The bar turns to the warning color from 75% and to the danger color at the limit, here of 100 shelves.
:::

:::go
`LowerIsBetter` suits a limit rather than a goal. The bar turns to the warning color from 75% and to the danger color at the limit, here of 100 shelves.
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/target-colors]{meta='preview="A stat card labelled Shelves in use showing 88 of 100 above an amber bar that is nearly full."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/target-colors]{meta='title="admin/widgets/stats.go"'}

:::go
[Thresholds API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Stat.Thresholds).
:::

## Links

:::rust
`url` makes the card lead to the records behind its figure. This stat links to the list's pending orders by a path written by hand.
:::

:::go
`URL` makes the card lead to the records behind its figure. This stat links to the list's pending orders by a path written by hand.
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/14]{meta='preview="A Pending stat card showing 12 and linking to the pending orders list."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/pending.go#widgets/stats/14]{meta='title="admin/widgets/pending.go"'}

:::rust
`ListUrl`, from `halogen::widgets`, builds the URL of a resource's list from the resource's type. In a function that returns `laravel::Result<[Stat; 2]>`, these entries link to the pending orders and the archived products.
:::

:::go
`widgets.NewListURL` builds the URL of a resource's list from the resource. These stats link to the pending orders and the archived products.
:::

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/15]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/15]{meta='title="admin/widgets/stats.go"'}

:::rust
`tab` selects a tab, `filter` takes a typed column and its value, and `filter_named` names any other filter, as [Query strings](../shared/records.md#query-grammar) lists them. `url` gives the absolute URL of the list, and fails when no panel of the resource's users is registered.
:::

:::go
`Tab` selects a tab, `Filter` takes a column and its value, and `FilterNamed` names any other filter, as [Query strings](../shared/records.md#query-grammar) lists them. A filter's value is a text, a list of texts, or a `schema.FilterValue` for a filter of several fields. `URL(ctx)` gives the list's URL in the panel and tenant of the request, and fails outside a request of the panel:

```text
halogen: a URL of the panel is in the panel of the request it serves, and the context carries none
```

[List URL API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#ListURL).
:::

## Testing

:::rust
Request the home page as an admin. `widget_data::<ShopOverview>().await` asserts that the page shows the widget and returns its data, with a reload of the widget's prop when the widget isn't eager. This test checks the first stat's label.
:::

:::go
Request the home page as an admin. `halogentest.StatsOverviewData[W]` asserts that the page shows the widget and returns its data, with a reload of the widget's prop when the widget isn't eager. It checks the data against the contract and returns a `schema.StatsOverview`. This test checks the first stat's label.
:::

::include[../../rust/examples/shop/docs/widgets/tests/samples/stats.rs#widgets/stats/16]{meta='title="tests/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/stats/tests/dashboard_test.go#widgets/stats/16]{meta='title="tests/dashboard_test.go"'}

Check the values against records that the test creates, and each audience's :rust[[visibility](../rust/testing/pages-and-widgets.md).]:go[[visibility](../rust/testing/pages-and-widgets.md) with `halogentest.AssertWidgetVisible[W]` and `AssertWidgetHidden[W]`.]

## See also

- How-to: [Build a dashboard](dashboards.md)
- How-to: [Write a widget](write-a-widget.md)
- Reference: [Chart widgets](charts.md)
- Testing: [Test pages, dashboards and widgets](../rust/testing/pages-and-widgets.md)
