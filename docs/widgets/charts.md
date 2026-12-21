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
api:
  rust: halogen::widgets::ChartWidget
  go: halogenhq.dev/halogen/widgets.Chart
---

:::rust
`ChartWidget` plots datasets over labels, or points, on a canvas, and offers the same values as a table through **Show the data**.
:::

:::go
`widgets.Chart` plots datasets over labels, or points, on a canvas, and offers the same values as a table through **Show the data**.
:::

## Usage

:::rust
`RevenuePerWeek::content` scopes the order query to the user and leaves out cancelled orders. A trend sums their totals by placement week over the last 16 weeks. The area chart joins the weeks with a smooth line and writes its axis in whole US dollars. `HEADING` and `DESCRIPTION` give the card's heading and the line under it. [Write a widget](write-a-widget.md) covers the widget's type, its context and its refreshes.
:::

:::go
`RevenuePerWeek`'s `Content` scopes the order query to the user and leaves out cancelled orders. A trend sums their totals by placement week over the last 16 weeks. The area chart joins the weeks with a smooth line and writes its axis in whole US dollars. The widget's `Heading` method gives the card's heading for the request, and its `Description` method the line under it. [Write a widget](write-a-widget.md) covers the widget's type, its context and its refreshes.
:::

::include[../../rust/examples/shop/src/admin/widgets/revenue_per_week.rs#widgets/charts/1]{meta='title="src/admin/widgets/revenue_per_week.rs"'}

::include[../../go/examples/shop/admin/widgets/revenue_per_week.go#widgets/charts/1]{meta='title="admin/widgets/revenue_per_week.go"'}

A chart loads its data and its drawing code as it scrolls into view, unless :rust[you [load it eagerly](write-a-widget.md#place-and-load-a-widget).]:go[its item is [`Eager`](write-a-widget.md#place-and-load-a-widget).] The renderer draws it with [Chart.js](https://www.chartjs.org/docs/latest/) in the panel's colors and fonts, and draws it again when the theme or the color scheme changes. A page that the [server renders](../rust/deployment/server-rendering.md) holds the canvas, the legend and the table, and the browser draws on the canvas once it has taken the page over.

The canvas is hidden from assistive technology, which reads the chart's values from the table that **Show the data** opens. The canvas takes no keyboard focus and its tooltip follows the pointer, so that table is the keyboard's way to the values too.

**Binds to:** labelled datasets of numbers, coordinate points, or aggregates over model columns.

:::rust
**Compiles only on:** a numeric column for `sum`, `avg`, `min` and `max`, a date or time column for a trend, and for a partition a column whose type has options or is a `bool`, or a foreign key with a text column of the related model for its labels, whose key the foreign key holds. A chart filter is a type that implements `ChartFilter`.
:::

:::go
**Compiles only on:** a `widgets.Summable` column for `Sum`, `Avg`, `Min` and `Max`, a `widgets.Moment` column for a trend, a comparable column for a partition by values, and a relationship's pointer field for a partition by related records, labelled by the related model's `string` field. A chart filter's options are a `widgets.Option`: a comparable type with a `Label` method that returns words or an `i18n.Label`, which each request reads in its own language.

<details>
<summary>Compiler rejection</summary>

`go build` refuses the revenue per week with its weeks bucketed by an order's number, a `string`:

```text
string does not satisfy "halogenhq.dev/halogen/widgets".Moment (string missing in time.Time | go.laravel.com/date.Date | *time.Time | *go.laravel.com/date.Date)
```

</details>
:::

## Options

:::rust
| Option | Method | Takes | Does |
|---|---|---|---|
| [Chart kinds](#chart-kinds) | `ChartWidget::new`, named constructors | `ChartType`, or nothing | Chooses the drawing. |
| [Category data](#category-data) | `labels`, `dataset` | Labels, a `Dataset` | Sets the categories and adds a series. |
| [Trends](#trends) | `trend` | A label, `&[TrendValue]` | Adds a series of time buckets. |
| [Partitions](#partitions) | `partition` | A label, `&[PartitionValue]` | Adds a series of groups, by a column's values or by related records. |
| [Stacking and direction](#stacking-and-direction) | `stacked`, `horizontal` | Nothing | Stacks the series or turns bars sideways. |
| [Value formatting](#value-formatting) | `y_axis`, `locale` | `NumberFormat`, a language tag | Formats the dates and the values. |
| [Drawing size and lines](#drawing-size-and-lines) | `curve`, `max_height`, `collapsible` | `Curve`, pixels, nothing | Sets the line's shape, the height and folding. |
| [Empty content](#empty-content) | `empty_state` | `EmptyState` | Replaces a chart without values. |
| [Chart filters](#chart-filters) | `filter` | `&F` | Offers a typed choice above the chart. |
:::

:::go
| Option | Method | Takes | Does |
|---|---|---|---|
| [Chart kinds](#chart-kinds) | `widgets.NewChart`, named constructors | `schema.ChartType`, or nothing | Chooses the drawing. |
| [Category data](#category-data) | `Labels`, `Dataset` | `...string`, a `*widgets.Dataset` | Sets the categories and adds a series. |
| [Trends](#trends) | `Trend` | A label, `[]widgets.TrendValue` | Adds a series of time buckets. |
| [Partitions](#partitions) | `Partition` | A label, `[]widgets.PartitionValue` | Adds a series of groups, by a column's values or by related records. |
| [Stacking and direction](#stacking-and-direction) | `Stacked`, `Horizontal` | Nothing | Stacks the series or turns bars sideways. |
| [Value formatting](#value-formatting) | `YAxis`, `Locale` | `schema.NumberFormat`, a language tag | Formats the dates and the values. |
| [Drawing size and lines](#drawing-size-and-lines) | `Curve`, `MaxHeight`, `Collapsible` | `schema.Curve`, pixels, nothing | Sets the line's shape, the height and folding. |
| [Empty content](#empty-content) | `EmptyState` | `*widgets.EmptyState` | Replaces a chart without values. |
| [Chart filters](#chart-filters) | `Filter` | The picked option, `...V` | Offers a typed choice above the chart. |
:::

A widget's place, span, loading, refreshes and audience belong to :rust[its registration, which]:go[`widgets.Item`, which `widgets.New` returns, as] [Write a widget](write-a-widget.md#place-and-load-a-widget) lists.

## Chart kinds

:::rust
`ChartWidget::new` takes a `ChartType`, and the named constructors are `line`, `bar`, `area`, `pie`, `doughnut`, `radar`, `polar_area`, `scatter` and `bubble`. A line, bar or area chart plots one value per label. `ChartWidget` and `Dataset` come from `halogen::widgets`.
:::

:::go
`widgets.NewChart` takes a `schema.ChartType`, and the named constructors are `NewLineChart`, `NewBarChart`, `NewAreaChart`, `NewPieChart`, `NewDoughnutChart`, `NewRadarChart`, `NewPolarAreaChart`, `NewScatterChart` and `NewBubbleChart`. A line, bar or area chart plots one value per label.
:::

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/2]{meta='preview="A bar chart of orders on Mon, Tue and Wed, at 12, 9 and 15."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/2]{meta='title="admin/widgets/charts.go"'}

A pie, doughnut or polar area chart draws its first dataset, a slice per label, clockwise from the top. A polar area chart's slices have equal angles, and their length is their value. `OrdersByStatus` draws a doughnut from a [partition](#partitions) of the orders placed in the last 30 days by status.

::include[../../rust/examples/shop/src/admin/widgets/orders_by_status.rs#widgets/charts/3]{meta='title="src/admin/widgets/orders_by_status.rs"'}

::include[../../go/examples/shop/admin/widgets/orders_by_status.go#widgets/charts/3]{meta='title="admin/widgets/orders_by_status.go"'}

:::rust
A radar chart draws a spoke per label and a polygon per dataset. A scatter chart takes `(x, y)` pairs through `Dataset::points`, and a bubble chart `(x, y, size)` triples through `Dataset::bubbles`. These points pair each product's price with its units sold.
:::

:::go
A radar chart draws a spoke per label and a polygon per dataset. A scatter chart takes `[2]float64` points, x and y, through `widgets.NewPointsDataset`, and a bubble chart `[3]float64` values, x, y and size, through `widgets.NewBubblesDataset`. These points pair each product's price with its units sold.
:::

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/4]{meta='preview="A scatter chart of two products, one priced at 49 with 120 units sold and one at 199 with 31."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/4]{meta='title="admin/widgets/charts.go"'}

:::rust
[Chart constructors](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html)
:::

:::go
[Chart constructors](https://pkg.go.dev/halogenhq.dev/halogen/widgets#NewChart)
:::

## Category data

:::rust
`labels` supplies the categories once, and each `Dataset::new(label, values)` adds a series whose values follow the labels' order. October's 210 orders and nine returns take the first place in their series. `Dataset::color` gives a series one of the panel's colors, and the chart's palette colors the others.
:::

:::go
`Labels` supplies the categories once, and each `widgets.NewDataset(label, values...)` adds a series whose values follow the labels' order. October's 210 orders and nine returns take the first place in their series. A dataset's `Color` gives the series one of the panel's colors, and the chart's palette colors the others.
:::

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/5]{meta='preview="A line chart from Oct to Dec with a blue Orders line that climbs from 210 to 301, a red Returns line along the bottom, and a legend."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/5]{meta='title="admin/widgets/charts.go"'}

A later :rust[`trend`]:go[`Trend`] or :rust[`partition`]:go[`Partition`] replaces the labels as it adds its dataset.

:::rust
[Dataset API](https://docs.rs/halogen/latest/halogen/widgets/struct.Dataset.html)
:::

:::go
[Dataset API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Dataset)
:::

## Trends

:::rust
A trend reads in the same shape as a stat: the query, then the buckets, then the aggregate as the terminal call. `Trend::of` takes the scoped query and a date or time column. `count` counts the rows of each bucket, and `sum`, `avg`, `min` and `max` compute over a numeric column. This widget's `content` counts the customers who signed up in each of the last 12 months.
:::

:::go
A trend reads in the same shape as a stat: the query, then the buckets, then the aggregate as the terminal call. `widgets.NewTrend` takes the scoped query and a function that returns the address of the model's date or time field. `Count` counts the rows of each bucket, and `Sum`, `Avg`, `Min` and `Max` compute over a numeric field that a function of the same kind names. Each terminal call takes the request's context. This widget counts the customers who signed up in each of the last 12 months.
:::

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/6]

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/6]{meta='title="admin/widgets/charts.go"'}

:::rust
| Method | Range |
|---|---|
| `per` | Minute, hour, day, week, month or year. A day by default. |
| `last` | The last buckets, the current one included. 30 by default, and zero counts as one. |
| `between` | The buckets of both civil dates and those between, in either order. |
| `first_day_of_week` | Moves a week's first day from Monday. |
:::

:::go
| Method | Range |
|---|---|
| `Per(schema.Interval)` | Minute, hour, day, week, month or year. A day by default. |
| `Last(count)` | The last buckets, the current one included. 30 by default, and zero counts as one. |
| `Between(from, to date.Date)` | The buckets of both civil dates and those between, in either order. |
| `FirstDayOfWeek(time.Weekday)` | Moves a week's first day from Monday. |
:::

A trend runs one aggregate query and fills the buckets without rows with zero. Timestamp buckets are in UTC. The renderer writes their labels in the page's locale, an hour's or a minute's in the user's time zone. The bucket still in progress shows as a lighter bar or a hollow point, and the table labels it **so far**. :go[An interval that `schema.Interval` doesn't name fails the terminal call with an error.]

A week adds up its days. An average of a :rust[`Decimal`]:go[`numeric.Decimal`] column, such as an order's :rust[`total`,]:go[`Total`,] adds the days' exact sums and counts and divides once, rounded to the sum's scale with a tie away from zero. An average of an integer or a float column weighs each day's average by its count of values. Each bucket's :rust[`aggregate`]:go[`Aggregate`] is then the :rust[`f64`]:go[`float64`] that the chart plots.

Each trend runs its own query, so trends drawn together need the same range. This loop runs one eight-week query for Germany and one for France.

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/7]

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/7]{meta='title="admin/widgets/charts.go"'}

:::rust
[Trend API](https://docs.rs/halogen/latest/halogen/widgets/struct.Trend.html)
:::

:::go
[Trend API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Trend)
:::

## Partitions

:::rust
A partition groups the query's rows by one column in a single `GROUP BY`. `Partition::of` takes the scoped query and the column, and the terminal call, `count`, `sum`, `avg`, `min` or `max`, ends the chain. `count` takes no column, and the others a numeric one. An average of a `Decimal` column divides each group's exact sum by its count, as a trend's does.

A column whose type has options, such as an enum that derives `HasOptions`, or a `bool`, names the groups by its values. `OrdersByStatus` has a slice for each `OrderStatus`, in the enum's order, with `0` for a status that no order holds. `true` and `false` read as the panel's messages `values.true` and `values.false`, **Yes** and **No** in English. Rows without a value count under **Other**, the panel's message `widgets.chart.other`, which shows when its value isn't `0`. A partition shows 49 values at most, and the rows of the values past them count under **Other** too.

A foreign key names its groups by the related records once `labels` names the related model's text column. `UnitsByProduct` groups the scoped order items by product, joins the products for their names and sums their quantities. Horizontal bars leave room for long names.
:::

:::go
A partition groups the query's rows in one `GROUP BY`, and its terminal call, `Count`, `Sum`, `Avg`, `Min` or `Max`, takes the request's context. `Count` takes no field, and the others a `widgets.Summable` one. An average of a `numeric.Decimal` column divides each group's exact sum by its count, as a trend's does.

`widgets.NewValuesPartition` takes the query and a function that returns the address of a column whose values name the groups. A `bool` column has a group for `true` and one for `false`, which read as the panel's messages `values.true` and `values.false`, **Yes** and **No** in English. Any other column takes its groups from `Options` or `EnumOptions`, as a select field does: `OrdersByStatus` has a slice for each `OrderStatus`, in their order, with `0` for a status that no order holds. A row without a value, or of a value that the options lack, counts under **Other**, the panel's message `widgets.chart.other`, which shows when its value isn't `0`. A partition shows 49 values at most, and the rows of the values past them count under **Other** too. A column that is neither a `bool` nor given options fails the terminal call:

```text
a partition by status names a group by each of its values: give it Options or EnumOptions
```

`widgets.NewPartition` groups by a belongs-to relationship and joins the related model for the groups' labels. `UnitsByProduct` groups the scoped order items by product and sums their quantities. Horizontal bars leave room for long names.
:::

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/8]{meta='title="src/admin/widgets/units_by_product.rs"'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/units_by_product.go#widgets/charts/8]{meta='title="admin/widgets/units_by_product.go"'}

:::rust
These groups are ordered by their labels, and rows without a related record are left out. A label of a model whose key the foreign key can't hold doesn't compile, and neither does an aggregate of a partition by a column that has neither options nor `true` and `false`, before `labels` names its related column.

[Partition API](https://docs.rs/halogen/latest/halogen/widgets/struct.Partition.html)
:::

:::go
`NewPartition` takes a function that returns the address of the relationship's field, and `Labels` one that returns the address of the related model's text field. Its groups are ordered by their labels, and rows without a related record are left out. A relationship of another kind fails the terminal call with an error, and so does a partition without `Labels`:

```text
a partition by product labels its groups by a column of the related model: give it Labels
```

[Partition API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Partition), [ValuesPartition API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#ValuesPartition)
:::

## Appearance

### Stacking and direction

:::rust
`stacked()` stacks the datasets' values on one another, as the parts of a whole. `horizontal()` lays a bar chart on its side, with the labels down the side, which leaves room for long labels.

[Stacking API](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.stacked)
:::

:::go
`Stacked` stacks the datasets' values on one another, as the parts of a whole. `Horizontal` lays a bar chart on its side, with the labels down the side, which leaves room for long labels.

[Stacking API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Chart.Stacked)
:::

### Value formatting

:::rust
`y_axis` formats the axis's ticks, the tooltips and the table's values. A `NumberFormat` takes a currency, decimal places, a divisor, a locale and compact notation. This one writes short amounts of dollars.
:::

:::go
`YAxis` formats the axis's ticks, the tooltips and the table's values. A `schema.NumberFormat` takes a currency, decimal places, a divisor, a locale and compact notation. This one writes short amounts of dollars.
:::

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/9]

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/9]{meta='title="admin/widgets/charts.go"'}

:::rust
`ChartWidget::locale` writes the dates and the values in a BCP 47 locale, such as `"vi-VN"`, in place of the page's, and a number format's own locale wins for the values. A tag that isn't BCP 47, such as `"vi_VN"`, panics.

[Value formatting API](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.y_axis)
:::

:::go
`Locale` writes the dates and the values in a BCP 47 locale, such as `vi-VN`, in place of the user's, and a number format's own locale wins for the values. A tag that isn't BCP 47, such as `vi_VN`, fails the widget's request with the problem.

[Value formatting API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Chart.YAxis)
:::

### Drawing size and lines

:::rust
`curve` takes `Curve::Linear`, `Curve::Smooth` or `Curve::Step` for lines and areas, linear by default, since a curve suggests values between the points that never happened. `max_height` caps the drawing's height in pixels.
:::

:::go
`Curve` takes `schema.CurveLinear`, `CurveSmooth` or `CurveStep` for lines and areas, linear by default, since a curve suggests values between the points that never happened. `MaxHeight` caps the drawing's height in pixels.
:::

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/10]

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/10]{meta='title="admin/widgets/charts.go"'}

:::rust
`collapsible()` adds a control that folds the chart. Folding hides the drawing and the data table, and keeps the heading and the controls.

[Drawing options](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.curve)
:::

:::go
`Collapsible` adds a control that folds the chart. Folding hides the drawing and the data table, and keeps the heading and the controls.

[Drawing options](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Chart.Curve)
:::

### Empty content

A chart needs labels and a dataset with values, or at least one coordinate point, and a value of zero counts. A chart without values shows **No data to show.**, or the heading, description and icon of its own :rust[`EmptyState`.]:go[`widgets.NewEmptyState`.]

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/11]{meta='preview="An empty chart card with a box icon, the heading Nothing sold yet and the line Units show here once an order holds the product."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/11]{meta='title="admin/widgets/charts.go"'}

:::rust
[Empty-content API](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.empty_state)
:::

:::go
[Empty-content API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Chart.EmptyState)
:::

## Chart filters

:::rust
A chart filter's options are a unit enum's variants, with the `HasLabel`, `HasOptions`, `Default`, `Serialize` and `Deserialize` derives. `context.chart_filter` reads the option that the user picked, and `filter` gives the chart that option, which it offers beside the others. This revenue totals every scoped order, cancelled ones included, over 13 weekly or 12 monthly buckets, and one `sum` ends whichever range the period chose.
:::

:::go
A chart filter's options are constants of a type of your own with a `Label` method. `Context.ChartFilter` takes the options and returns the one that the user picked, and `Filter` gives the chart the picked option and every option, which it offers in their order. This revenue totals every scoped order, cancelled ones included, over 13 weekly or 12 monthly buckets, and one `Sum` ends whichever range the period chose.
:::

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/12]{meta='title="src/admin/widgets/revenue.rs"'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/revenue.go#widgets/charts/12]{meta='title="admin/widgets/revenue.go"'}

An option's value is its :rust[serde name,]:go[text, as `fmt.Sprint` writes it,] which travels under the widget's name, as `revenue[filter]=year`. The labels read in the request's locale. A missing or unknown value reads as the :rust[type's default,]:go[first option,] here the quarter. Choosing another option reloads the chart alone, once the panel's writes have finished.

:::rust
[Filter API](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.filter)
:::

:::go
[Filter API](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Chart.Filter)
:::

## Testing

:::rust
`widget_data` reads a widget's data from the page: the page's own when the widget is eager, or else the partial reload that the browser sends as the chart scrolls into view. For a `ChartWidget`, it returns the `schema::Chart`. This test opens the dashboard as an admin and checks that `RevenuePerWeek` has 16 labels.
:::

:::go
`halogentest.ChartData[W]` reads the chart's data from the page: the page's own when the widget is eager, or else the partial reload that the browser sends as the chart scrolls into view. It checks the data against the contract and returns its `schema.Chart`. This test opens the dashboard as an admin and checks that `RevenuePerWeek` has 16 labels.
:::

::include[../../rust/examples/shop/docs/widgets/tests/samples/charts.rs#widgets/charts/13]{meta='title="tests/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/charts/tests/dashboard_test.go#widgets/charts/13]{meta='title="tests/dashboard_test.go"'}

For a filtered chart, also check the interval and dataset values for each choice. [Test pages, dashboards and widgets](../rust/testing/pages-and-widgets.md) covers the other widgets and the dashboard's filters.

## See also

- How-to: [Write a widget](write-a-widget.md)
- How-to: [Build a dashboard](dashboards.md)
- Reference: [Stats widgets](stats.md)
- Testing: [Test pages, dashboards and widgets](../rust/testing/pages-and-widgets.md)
