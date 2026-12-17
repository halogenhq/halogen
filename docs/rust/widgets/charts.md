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

`ChartWidget` plots a series or a set of coordinates. Users can choose **Show the data** to read the same values in a table.

## Usage

In `RevenuePerWeek::content`, scope the order query and exclude cancelled orders. Sum totals by placement week for 16 weeks. The area chart uses a smooth line and formats the axis in whole US dollars.

::include[../../../rust/examples/shop/src/admin/widgets/revenue_per_week.rs#widgets/charts/1]{meta='title="src/admin/widgets/revenue_per_week.rs"'}

By default, the chart loads its data and drawing code when it comes into view. Choose [eager loading](write-a-widget.md#place-and-load-a-widget) to include data with the page. Assistive technology reads the table in place of the drawing.

**Binds to** labelled series, coordinates or model aggregates.

**Compiles only on** numeric columns for numeric aggregates, date or time columns for trends, columns with options or of `bool` for partitions by their values, and related text columns for partition labels. A selection type must implement `ChartFilter`.

## Options

| Option | Method | Takes | Effect |
|---|---|---|---|
| [Chart kinds](#chart-kinds) | `new` or named constructor | `ChartType` or no argument | Select the drawing |
| [Category data](#category-data) | `labels`, `dataset` | Labels, `Dataset` | Set categories and append series |
| [Trends](#trends) | `trend` | Label, `&[TrendValue]` | Plot time buckets |
| [Partitions](#partitions) | `partition` | Label, `&[PartitionValue]` | Plot groups by a column's values |
| [Stacking and direction](#stacking-and-direction) | `stacked`, `horizontal` | No argument | Stack values or turn bars sideways |
| [Value formatting](#value-formatting) | `y_axis`, `locale` | `NumberFormat`, language tag | Format values and dates |
| [Drawing size and lines](#drawing-size-and-lines) | `curve`, `max_height`, `collapsible` | `Curve`, pixels, no argument | Change line shape, height or folding |
| [Empty content](#empty-content) | `empty_state` | `EmptyState` | Explain missing data |
| [Chart filters](#chart-filters) | `filter` | `&F` | Offer a choice above the chart |

## Chart kinds

Pass a `ChartType` to `ChartWidget::new` or use a named constructor. `line`, `bar` and `area` plot one value per label. Import `ChartWidget` and `Dataset` from `halogen::widgets` to build this three-day bar chart.

::include[../../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/2]{meta='preview="A bar chart of orders on Mon, Tue and Wed, at 12, 9 and 15."'}

`pie`, `doughnut` and `polar_area` draw the first series with a slice per label. Polar areas use equal angles and vary the radius. `OrdersByStatus` builds a doughnut from a [partition](#partitions) of the orders placed in the last 30 days by status.

::include[../../../rust/examples/shop/src/admin/widgets/orders_by_status.rs#widgets/charts/3]{meta='title="src/admin/widgets/orders_by_status.rs"'}

`radar` draws a spoke per label and a polygon per series. For `scatter`, pass `(x, y)` pairs to `Dataset::points`. These points pair each product's price with units sold. For `bubble`, pass `(x, y, size)` triples to `Dataset::bubbles`.

::include[../../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/4]{meta='preview="A scatter chart of two products, one priced at 49 with 120 units sold and one at 199 with 31."'}

## Category data

Supply labels once and add each dataset in matching order. Here October's 210 orders and nine returns occupy the first position in their respective series.

::include[../../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/5]{meta='preview="A line chart from Oct to Dec with a blue Orders line that climbs from 210 to 301, a red Returns line along the bottom, and a legend."'}

`Dataset::color` overrides the palette for one series. Adding a trend or partition replaces the chart's labels as it adds a dataset.

## Trends

A trend reads in the same shape as a stat and as laravel-trend: the query, then the buckets, then the aggregate as the terminal call. In the widget's async `content` method, count customer signups by month. `Trend::of` takes the scoped builder and the date column, and `count` ends the chain. `sum`, `avg`, `min` and `max` end it with a numeric column instead.

::include[../../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/6]

| Method | Range |
|---|---|
| `per` | Minute, hour, day (default), week, month or year |
| `last` | Includes the current bucket. Defaults to 30 and treats zero as one. |
| `between` | Includes both civil dates' buckets |
| `first_day_of_week` | Changes the Monday start |

One aggregate query supplies a trend. Empty buckets get zero. Timestamps group in UTC. Hour and minute labels use the user's time zone. The open bucket has a lighter bar or hollow point and the table marks it **so far**.

For decimal averages, Halogen combines sums and counts before dividing. A weekly average therefore weights each day's values by count. The chart plots the resulting `aggregate` as `f64`.

Keep the range identical across series. This loop runs one eight-week query for Germany and one for France.

::include[../../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/7]

## Partitions

A partition groups the query's rows by one column in a single `GROUP BY`. `Partition::of` takes the scoped builder and the column, and the aggregate ends the chain. `count` takes no column, and `sum`, `avg`, `min` and `max` take a numeric one. Decimal averages divide each group's exact sum by its count.

A column whose type has options, such as an enum that derives `HasOptions`, or a `bool`, names the groups by its values. `OrdersByStatus` has a slice for each `OrderStatus`, in the enum's order, with `0` for a status that no order holds. `true` and `false` read as the panel's messages `values.true` and `values.false`, **Yes** and **No** in English. Rows without a value count under **Other**, the panel's message `widgets.chart.other`, which shows when its value isn't `0`. A partition shows 49 values at most, and the rows of the values past them count under **Other** too.

A foreign key is named by the related records once `labels` names the related model's text column. `UnitsByProduct` groups scoped order items by product key, joins the products for their names and sums the quantities. Horizontal bars leave room for longer names.

::include[../../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/8]{meta='title="src/admin/widgets/units_by_product.rs"'}

These groups sort by label and leave out the rows without a related record. A label of a model whose key the foreign key can't hold fails to compile, and so does an aggregate of a partition by a column that has neither options nor `true` and `false` before `labels` names its related column.

## Appearance

### Stacking and direction

Call `stacked()` to add the series vertically within each category. Use `horizontal()` on a bar chart to put the labels beside the bars.

### Value formatting

`y_axis` applies a `NumberFormat` to ticks, tooltips and table values. This helper sets compact USD amounts. Add a dataset to supply the values.

::include[../../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/9]

The format also accepts decimal places, a divisor and a locale. `ChartWidget::locale` sets a BCP 47 tag for dates and values. A number format's locale takes precedence for numbers. Invalid tag syntax panics during construction.

### Drawing size and lines

Lines and areas default to `Curve::Linear`. Pass `Curve::Smooth` or `Curve::Step` to `curve` to change the joins. Limit a line drawing to 240 pixels with `max_height`.

::include[../../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/10]

`collapsible()` lets users fold the drawing and table while retaining the heading and controls.

### Empty content

Supply labels and a series of values, or at least one coordinate point. Zero is a value. An empty chart says **No data to show.** Give it a more specific heading, description and icon with `EmptyState`.

::include[../../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/11]{meta='preview="An empty chart card with a box icon, the heading Nothing sold yet and the line Units show here once an order holds the product."'}

## Chart filters

Read the selected `Period` with `context.chart_filter` and pass it to `filter`. This version totals all scoped orders, including cancelled ones. It switches between 13 weekly and 12 monthly buckets, and one `sum` ends whichever range the period chose.

::include[../../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/12]{meta='title="src/admin/widgets/revenue.rs"'}

Use a unit enum with the label, options, default and serde derives shown above. The URL stores the serde value as `revenue[filter]=year`. Missing or unknown values select the default quarter. A selection reloads the chart after pending writes finish.

## Testing

Request the home dashboard as an admin and load `RevenuePerWeek` with `widget_data`. The test checks that the returned `schema::Chart` has 16 labels.

::include[../../../rust/examples/shop/docs/widgets/tests/samples/charts.rs#widgets/charts/13]{meta='title="tests/dashboard.rs"'}

For a filtered chart, also check the interval and dataset values for each choice.

## See also

- How-to: [Write a widget](write-a-widget.md)
- How-to: [Build a dashboard](dashboards.md)
- Reference: [Stats widgets](stats.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
