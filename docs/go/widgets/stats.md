---
title: Stats widgets
description: Display scoped counts, aggregates, moments, sizes and lengths of time with comparisons, sparklines and links to the measured records.
type: reference
related:
  - widgets/write-a-widget
  - widgets/charts
  - testing/pages-and-widgets
prerequisites:
  - widgets
filament: StatsOverviewWidget
---

`widgets.StatsOverview` arranges labelled figures as cards, each with an optional comparison, description and sparkline.

## Usage

Build the aggregates in the widget's `Content` method, over scoped queries:

::include[../../../go/examples/shop/docs/widgets/stats/widgets/shop_overview.go#widgets/stats/1]{meta='title="admin/widgets/shop_overview.go"'}

A widget is a type, usually an empty struct, whose `Content` method builds its content for the request, as [Write a widget](write-a-widget.md) describes. Its name on the page is the type's name in kebab case, `shop-overview`. A computed card reads in one shape: `widgets.NewStatAggregate` takes the query, `Label` and `ComparePrevious` shape the card, and the aggregate, `Count`, `Sum`, `Avg`, `Min` or `Max`, ends the chain, runs its queries and gives a `*widgets.Stat`, whose methods set how the card looks. The browser writes numbers, moments, sizes and lengths of time in the page's locale and time zone, text that you give stays text, and a missing value shows as a dash.

**Binds to:** model queries, `*model.Builder[M]`, for counts and aggregates; a number, a string or a `widgets.Formatted` value that you give `widgets.NewStat`.

**Compiles only on:** a `widgets.Summable` column for sums, averages, minima and maxima: one of Go's number types or a `numeric.Decimal` of `go.laravel.com/numeric`, or a pointer to one for a nullable column. A period comparison takes a `widgets.Moment` column: a `time.Time` or a `date.Date` of `go.laravel.com/date`, or a pointer to either.

<details>
<summary>Compiler rejection</summary>

`go build` refuses the overview with its revenue summed over an order's number, a `string`:

```text
string does not satisfy "halogenhq.dev/halogen/widgets".Summable (string missing in ~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64 | ~float32 | ~float64 | go.laravel.com/numeric.Decimal | *int | *int32 | *int64 | *uint | *uint32 | *uint64 | *float32 | *float64 | *go.laravel.com/numeric.Decimal)
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Cards](#cards) | `widgets.NewStatsOverview` | `...*widgets.Stat` | Sets the cards and their order. |
| [Empty content](#empty-content) | `EmptyState` | `*widgets.EmptyState` | Replaces an overview without stats. |
| [Supplied values](#supplied-values) | `widgets.NewStat` | A label, and a number, a text or a `widgets.Formatted` | Shows your application's data. |
| [Moments, sizes and lengths of time](#formatted-values) | `widgets.Since`, `Date`, `DateTime`, `Time`, `Bytes`, `Duration` | A `time.Time`, a count of bytes or a `time.Duration` | Writes it in the reader's locale and time zone. |
| [Counts](#counts) | `Count` | `ctx` | Counts records. |
| [Numeric aggregates](#numeric-aggregates) | `Sum`, `Avg`, `Min`, `Max` | `ctx`, `func(m *M) *V` | Computes a value over a column. |
| [Record scope](#record-scope) | `widgets.NewStatAggregate`, `Context.Scope` | `*model.Builder[M]` | Chooses the records, those that the user may list. |
| [Labels](#labels) | `Label` | Text | Replaces the aggregate's label. |
| [Period comparisons](#period-comparisons) | `ComparePrevious` | `func(m *M) *T`, days | Compares two consecutive periods. |
| [Money](#money) | `Money` | A currency code | Formats the value as an amount. |
| [Locale](#locale) | `Locale` | A language tag | Writes the number in another locale. |
| [Icons](#icons) | `Icon` | `schema.Icon` | Adds an icon beside the label. |
| [Descriptions](#descriptions) | `Description`, `DescriptionIcon` | Text; `schema.Icon` | Adds supporting text and its icon. |
| [Values in a description](#description-values) | `DescriptionValue` | A name and a `widgets.Formatted` | Writes a moment, a size or a length of time in the description. |
| [Sparklines](#sparklines) | `Chart` | `...float64` | Plots a sequence under the value. |
| [Colors](#colors) | `Color`, `DescriptionColor`, `ChartColor` | `schema.Color` | Colors the description and the sparkline. |
| [Links](#links) | `URL`; `widgets.NewListURL` | A URL; a resource | Makes the card lead to a page. |

The setters of a widget's place, its span, its loading and who sees it belong to `widgets.Item`, which `widgets.New` returns, in the [widgets package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Item).

## Overview content

### Cards

Give the stats in the order the user reads them. An overview spans the full grid unless its item's `ColumnSpan` says otherwise:

::include[../../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/2]{meta='title="admin/widgets/stats.go"'}

[Overview API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#StatsOverview).

### Empty content

An overview without stats shows its `EmptyState`, or nothing when it has none. `widgets.NewEmptyState` takes the heading, and `Description`, `Icon` and `Action` add the rest:

::include[../../../go/examples/shop/docs/widgets/stats/widgets/customer_spend.go#widgets/stats/3]{meta='title="admin/widgets/customer_spend.go"'}

`Context.RecordKey` gives the route key of the record whose page shows the widget, and an empty string on a dashboard. `CreateURL` gives the orders' create page in the panel and tenant of the request. An overview that holds a stat whose value is zero isn't empty. [Empty-state API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#EmptyState).

## Values

### Supplied values

`widgets.NewStat` shows a value that your code computes elsewhere, or text such as the carrier's name:

::include[../../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/4]{meta='title="admin/widgets/stats.go"'}

The value is any of Go's number types, a string or a [`widgets.Formatted`](#formatted-values) value. An integer past 2^53 travels as text, so the browser keeps every digit, and a float that is no number, such as `math.NaN()`, shows as a missing value. [Stat constructor](https://pkg.go.dev/halogenhq.dev/halogen/widgets#NewStat).

### Moments, sizes and lengths of time [#formatted-values]

A `widgets.Formatted` value carries how to write it, and the user's browser writes it in their locale and a moment in their time zone, so no server words it:

| Function | Takes | Shows |
|---|---|---|
| `widgets.Since` | `time.Time` | How long ago, or how far ahead, as in "3 hours ago" |
| `widgets.Date`, `DateTime`, `Time` | `time.Time` | The date, the date and time, or the time, as a text column does |
| `widgets.Bytes` | `int64` | The largest unit of 1,000 that keeps it at one or more, as in "1.3 GB" |
| `widgets.Duration` | `time.Duration` | Its largest unit and the one below it, as in "1 day, 7 hr" |

::include[../../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/formatted-values]{meta='title="admin/widgets/stats.go"'}

A `Formatted` value takes no `Money` or `Locale`, which format a number, and either fails the overview:

```text
the Product images stat's value is a moment, a size or a length of time, which Money doesn't write: drop it
```

[Formatted API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Formatted).

### Counts

`Count` counts the rows of the stat's query. The model's name in the plural is the stat's label unless you give another, so a count of `models.Customer` is labelled **Customers**:

::include[../../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/5]{meta='title="admin/widgets/stats.go"'}

[Count API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#StatAggregate.Count).

### Numeric aggregates

`Sum`, `Avg`, `Min` and `Max` take the context and a column, a function that returns the pointer to a field of the model, whose label is the stat's. A sum of no records is zero, as Laravel's `sum` is, and any other aggregate of no records is a missing value:

::include[../../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/6]{meta='title="admin/widgets/stats.go"'}

A sum, a minimum or a maximum keeps the column's kind of number. An integer travels as a JSON number up to 2^53 and as text past it, and a `numeric.Decimal` always travels as text, which the card formats as a number with every digit kept.

An average of an integer or a float column is a float, which the database computes. An average of a `numeric.Decimal` column, such as an order's `Total`, is exact: one query reads the column's sum and its count of values, and Halogen divides them as decimals and rounds to the sum's scale, with a tie away from zero as the databases round it. On PostgreSQL that scale is the column's, so the average of orders of `10.00` and `10.25` is `10.13`. SQLite stores a decimal as an integer or a float and sums it as a float, so there the scale is the float's: orders of `10.00`, `10.00` and `10.01` average `10.003333333333333`.

[Aggregate API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#StatAggregate).

### Record scope

`widgets.NewStatAggregate` takes the query whose rows the stat aggregates, and every stat names one. `Context.Scope` narrows a query to the records that the user may list through its model's resource in the panel: its tenant's, and those its `QueryFunc` keeps. A model without a resource keeps its query. Pass the scoped query, with any condition of your own:

::include[../../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/7]{meta='title="admin/widgets/stats.go"'}

A stat over `model.Query[M]()` alone reads every row of the table, whatever the resource's scope.

[Scope API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Context.Scope).

### Labels

`Label` replaces the aggregate's label, the model's or the column's, before the terminal call runs its queries. Word it so that it names the period and the unit it measures.

[Label API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#StatAggregate.Label).

### Period comparisons

`ComparePrevious` takes the date column and a number of days. The stat counts the last days alone and compares them with the period of the same length before them, in two queries. Zero days count as one:

::include[../../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/8]{meta='title="admin/widgets/stats.go"'}

A rise shows in the success color and a fall in the danger color. A previous value of zero, or none, leaves the comparison out. The direction alone doesn't say whether the result is good for the business, so word the label to make that plain.

A negative number of days makes the terminal call return an error, and the widget's content fails with it:

```text
the New customers stat: a stat compares the last -30 days with the days before them: give ComparePrevious one day or more
```

[Comparison API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#StatAggregate.ComparePrevious).

### Money

`Money` takes a three-letter ISO 4217 currency code, which it uppercases:

::include[../../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/9]{meta='title="admin/widgets/stats.go"'}

A code of another shape fails the overview, as an error that `Content` returns does:

```text
the currency of the Shipping, this month stat is an ISO 4217 code, such as "EUR", not "dollars"
```

[Money API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Stat.Money).

### Locale

`Locale` takes a BCP 47 tag such as `vi-VN`, which writes the number in place of the page's locale. The comparison keeps the page's locale. A tag of another shape, such as `vi_VN`, fails the overview:

```text
the locale of the Revenue stat: "vi_VN" isn't a BCP 47 language tag, such as "vi" or "vi-VN"
```

[Locale API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Stat.Locale).

## Appearance

### Icons

`Icon` places an icon beside the label:

::include[../../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/10]{meta='title="admin/widgets/stats.go"'}

[Icon API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Stat.Icon).

### Descriptions

`Description` adds supporting text under the value, words or a catalog's label in the request's locale, and `DescriptionIcon` draws an icon beside it when there is one:

::include[../../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/11]{meta='title="admin/widgets/stats.go"'}

[Description API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Stat.Description).

### Values in a description [#description-values]

`DescriptionValue` gives a `:name` of the description its [`widgets.Formatted`](#formatted-values) value, which the browser writes in place, as `:placed` here. A catalog's message keeps a `:name` that its own replacements don't give, so the description can come from your catalog. A `:name` without a value shows as it is:

::include[../../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/description-values]{meta='title="admin/widgets/stats.go"'}

[Description value API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Stat.DescriptionValue).

### Sparklines

`Chart` takes the points of a line in order, and a line needs at least two. A trend gives evenly spaced buckets, whose `Aggregate` is each bucket's value:

::include[../../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/12]{meta='title="admin/widgets/stats.go"'}

The trend's methods are on the [Chart widgets](charts.md#trends) page. [Sparkline API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Stat.Chart).

### Colors

`Color` colors the description and the sparkline, and `DescriptionColor` and `ChartColor` override each of those parts. A comparison's color keeps following its direction:

::include[../../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/13]{meta='title="admin/widgets/stats.go"'}

[Color API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Stat.Color).

## Links

`URL` makes the card lead to the records behind its figure:

::include[../../../go/examples/shop/docs/widgets/stats/widgets/pending.go#widgets/stats/14]{meta='title="admin/widgets/pending.go"'}

`widgets.NewListURL` builds the link to a resource's list from the resource, rather than from a panel path written by hand:

::include[../../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/15]{meta='title="admin/widgets/stats.go"'}

`Tab` selects a tab, `Filter` takes a column and `FilterNamed` names any other filter, as [Query strings](../../shared/query.md#query-grammar) lists them. `URL(ctx)` gives the list's URL in the panel and tenant of the request, and fails outside a request of the panel:

```text
halogen: a URL of the panel is in the panel of the request it serves, and the context carries none
```

[List URL API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#ListURL).

## Testing

`halogentest.StatsOverviewData[W]` reads the overview's data from the page: the page's own when the widget is eager, or else the partial reload for the widget's prop that the browser sends. It checks the data against the contract and returns its `schema.StatsOverview`. `halogentest.AssertWidgetVisible[W]` and `AssertWidgetHidden[W]` check who sees the widget:

::include[../../../go/examples/shop/docs/widgets/stats/tests/dashboard_test.go#widgets/stats/16]{meta='title="tests/dashboard_test.go"'}

Also check the values with known records, and each audience's [visibility](../testing/pages-and-widgets.md).

## See also

- How-to: [Build a dashboard](dashboards.md)
- How-to: [Write a widget](write-a-widget.md)
- Reference: [Chart widgets](charts.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
