---
title: Chart widgets
description: Plot scoped trends, grouped totals and coordinate datasets with typed filters and an accessible data table.
type: reference
related:
  - widgets/write-a-widget
  - widgets/stats
  - testing/pages-and-widgets
prerequisites:
  - widgets
filament: ChartWidget
---

`widgets.Chart` plots datasets and offers the same values as a table through **Show the data**.

## Usage

Compute a scoped trend in the widget's `Content` method and give it to the chart. [Write a widget](write-a-widget.md) covers the widget's type, its context and its refreshes.

::include[../../../go/examples/shop/admin/widgets/revenue_per_week.go#widgets/charts/1]{meta='title="admin/widgets/revenue_per_week.go"'}

A widget's `Heading` method gives its heading for the request, and its `Description` method the line under it. A chart loads its data and its drawing code as it scrolls into view, unless its item is `Eager`. The drawing is hidden from assistive technology, which reads the data table instead.

**Binds to:** labelled numeric datasets, coordinate points, or aggregates over model columns.

**Compiles only on:** a `widgets.Summable` column for numeric aggregates, a `widgets.Moment` column for trends, a pointer to a belongs-to relationship's field for a partition by related records, labelled by a pointer to the related model's `string` field, and a comparable column for a partition by values. A chart filter's options are a `widgets.Option`: a comparable type with a `Label` method that returns words or an `i18n.Label`, which each request reads in its own language.

<details>
<summary>Compiler rejection</summary>

`go build` refuses the revenue per week with its weeks bucketed by an order's number, a `string`:

```text
string does not satisfy "halogenhq.dev/halogen/widgets".Moment (string missing in time.Time | go.laravel.com/date.Date | *time.Time | *go.laravel.com/date.Date)
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Chart kinds](#chart-kinds) | `widgets.NewChart`, named constructors | `schema.ChartType`; nothing | Chooses the drawing. |
| [Category data](#category-data) | `Labels`, `Dataset` | `...string`; `*widgets.Dataset` | Supplies the series. |
| [Trends](#trends) | `Trend` | label, `[]widgets.TrendValue` | Adds a series of time buckets. |
| [Partitions](#partitions) | `Partition` | label, `[]widgets.PartitionValue` | Adds a series of labelled groups, by related record or by value. |
| [Stacking and direction](#stacking-and-direction) | `Stacked`, `Horizontal` | nothing | Stacks the series or turns bars sideways. |
| [Value formatting](#value-formatting) | `YAxis`, `Locale` | `schema.NumberFormat`; language tag | Formats the dates and the values. |
| [Drawing size and lines](#drawing-size-and-lines) | `Curve`, `MaxHeight`, `Collapsible` | `schema.Curve`; pixels; nothing | Sets the line's shape, the height and folding. |
| [Empty content](#empty-content) | `EmptyState` | `*widgets.EmptyState` | Replaces a chart without values. |
| [Chart filters](#chart-filters) | `Filter` | picked option, `...V` | Offers a typed selection above the chart. |

The setters of a widget's place, its span, its loading, its refreshes and who sees it belong to `widgets.Item`, which `widgets.New` returns, in the [widgets package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Item).

## Chart kinds

`widgets.NewChart(schema.ChartType)` chooses the kind, and the named constructors are `NewLineChart`, `NewBarChart`, `NewAreaChart`, `NewPieChart`, `NewDoughnutChart`, `NewRadarChart`, `NewPolarAreaChart`, `NewScatterChart` and `NewBubbleChart`.

A line, bar or area chart plots one value per category:

::include[../../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/2]{meta='title="admin/widgets/charts.go"'}

A pie, doughnut or polar-area chart draws its first dataset, a slice per label. A polar-area chart's slices have equal angles and radii by their values. This doughnut counts the recent orders of each status with a [partition](#partitions):

::include[../../../go/examples/shop/admin/widgets/orders_by_status.go#widgets/charts/3]{meta='title="admin/widgets/orders_by_status.go"'}

A radar chart draws a spoke per label and a polygon per dataset. A scatter chart takes `[2]float64` points, x and y, and a bubble chart `[3]float64` values, x, y and size:

::include[../../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/4]{meta='title="admin/widgets/charts.go"'}

[Chart constructors](https://pkg.go.dev/halogenhq.dev/halogen/widgets#NewChart).

## Category data

`Labels` supplies the categories, and `Dataset` adds a series, `widgets.NewDataset(label, values...)`. `widgets.NewPointsDataset` and `NewBubblesDataset` take coordinates. A dataset's `Color` gives the series a panel color, and the chart's palette colors the others:

::include[../../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/5]{meta='title="admin/widgets/charts.go"'}

A series' values follow the labels' order. A later `Trend` or `Partition` replaces the labels as it adds its dataset.

[Dataset API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Dataset).

## Trends

A trend reads in the same shape as a stat: the query, then the buckets, then the aggregate as the terminal call. `widgets.NewTrend` takes the query and a pointer to its model's date or time field. `Count` counts the rows of each bucket, and `Sum`, `Avg`, `Min` and `Max` compute over a numeric column, each with the request's context:

::include[../../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/6]{meta='title="admin/widgets/charts.go"'}

| Method | Behaviour |
|---|---|
| `Per(schema.Interval)` | Minute, hour, day, week, month or year; a day by default. |
| `Last(count)` | Ends at the current bucket; 30 by default, and zero counts as one. |
| `Between(from, to date.Date)` | Includes the buckets of both civil dates. |
| `FirstDayOfWeek(time.Weekday)` | Moves a week's first day from Monday. |

A trend runs one aggregate query and fills the buckets without rows with zero. Timestamp buckets are in UTC. The labels follow the formatting locale, and an hour's or a minute's label is in the user's time zone. The bucket still in progress shows as a lighter bar or a hollow point, and the table labels it “so far”. An interval that `schema.Interval` doesn't name fails the terminal call with an error.

An average of a `numeric.Decimal` column, such as an order's `Total`, reads each bucket's sum and count of values, and divides them as decimals, rounded to the sum's scale with a tie away from zero. A week adds up its days' sums and counts before it divides once, so no day's rounding carries into the week. An average of an integer or a float column is the database's, and a week weighs each day's average by its count of values. Each bucket's `Aggregate` is then the `float64` that the chart plots.

Each trend runs its own query, so trends drawn together need the same range:

::include[../../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/7]{meta='title="admin/widgets/charts.go"'}

[Trend API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Trend).

## Partitions

A partition groups the query's rows in one `GROUP BY`, and its terminal call, `Count`, `Sum`, `Avg`, `Min` or `Max`, takes the request's context. `Count` takes no column, and the others a `widgets.Summable` one. An average of a `numeric.Decimal` column divides each group's sum by its count of values as decimals, as a trend's does.

`widgets.NewValuesPartition` takes the query and a pointer to a column whose values name the groups. A `bool` column has a group for `true` and one for `false`, which read as the panel's messages `values.true` and `values.false`, **Yes** and **No** in English. Any other column takes its groups from `Options` or `EnumOptions`, as a select field does: `OrdersByStatus` above has a slice for each `OrderStatus`, in their order, with `0` for a status that no order holds. A row without a value, or of a value that the options lack, counts under **Other**, the panel's message `widgets.chart.other`, which shows when its value isn't `0`. A partition shows 49 values at most, and the rows of the values past them count under **Other** too. A column that is neither a `bool` nor given options fails the terminal call:

```text
a partition by status names a group by each of its values: give it Options or EnumOptions
```

`widgets.NewPartition` groups by a belongs-to relationship and joins the related model for the groups' labels, which `Labels` names. This chart totals the units sold of each product:

::include[../../../go/examples/shop/docs/widgets/charts/widgets/units_by_product.go#widgets/charts/8]{meta='title="admin/widgets/units_by_product.go"'}

`NewPartition` takes a pointer to the relationship's field of the model, and `Labels` a pointer to the related model's text field. Its groups are ordered by their labels, and rows without a related record are left out. A relationship of another kind fails the terminal call with an error, and so does a partition without `Labels`:

```text
a partition by product labels its groups by a column of the related model: give it Labels
```

[Partition API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Partition), [ValuesPartition API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#ValuesPartition).

## Appearance

### Stacking and direction

`Stacked` stacks the datasets' values on one another. `Horizontal` turns a bar chart sideways, which leaves room for long category labels.

[Stacking API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Chart.Stacked).

### Value formatting

`YAxis` formats the ticks, the tooltips and the table's values. A `schema.NumberFormat` takes a currency, decimal places, a divisor, a locale and compact notation:

::include[../../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/9]{meta='title="admin/widgets/charts.go"'}

`Locale` sets the formatting of dates and values with a BCP 47 tag, and a number format's own locale wins for values. The chart sends the tag as you give it, so write it with a hyphen, as `vi-VN`.

[Value formatting API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Chart.YAxis).

### Drawing size and lines

`Curve` takes `schema.CurveLinear`, `CurveSmooth` or `CurveStep` for lines and areas, linear by default. `MaxHeight` caps the drawing's height in pixels:

::include[../../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/10]{meta='title="admin/widgets/charts.go"'}

`Collapsible` adds a control that folds the chart. Folding hides the drawing and the data table, and keeps the heading and the controls.

[Drawing options](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Chart.Curve).

### Empty content

A chart needs labels and a dataset with values, or at least one coordinate point, and a value of zero counts. A chart without values shows **No data to show.**, or its own empty state:

::include[../../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/11]{meta='title="admin/widgets/charts.go"'}

[Empty-content API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Chart.EmptyState).

## Chart filters

A chart filter's options are constants of a type of your own with a `Label` method. `Context.ChartFilter` reads the option that the user picked, and `Filter` gives the chart the picked option and every option, which it offers in their order:

::include[../../../go/examples/shop/docs/widgets/charts/widgets/revenue.go#widgets/charts/12]{meta='title="admin/widgets/revenue.go"'}

An option's value is its text, as `fmt.Sprint` writes it, and travels under the widget's name, as `revenue[filter]=year`. The first option is the default, and a missing or unknown value reads as it. Choosing another option reloads the chart once the panel's writes have finished.

[Filter API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Chart.Filter).

## Testing

`halogentest.ChartData[W]` reads the chart's data from the page: the page's own when the widget is eager, or else the partial reload that the browser sends as the chart scrolls into view. It checks the data against the contract and returns its `schema.Chart`. Check its labels, its datasets' values and its interval:

::include[../../../go/examples/shop/docs/widgets/charts/tests/dashboard_test.go#widgets/charts/13]{meta='title="tests/dashboard_test.go"'}

For a filtered chart, also check the interval and dataset values for each choice. [Test pages, dashboards and widgets](../testing/pages-and-widgets.md) covers the other widgets and the dashboard's filters.

## See also

- How-to: [Write a widget](write-a-widget.md)
- How-to: [Build a dashboard](dashboards.md)
- Reference: [Stats widgets](stats.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
