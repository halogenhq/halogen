---
title: Charts
description: Plot categories, coordinates, time series and grouped totals, and let the viewer change a chart’s period.
type: reference
related:
  - widgets
  - widgets/stats
  - widgets/dashboards
  - test-and-deploy/test-resources
filament: ChartWidget
api:
  rust: halogen::widgets::ChartWidget
  go: halogenhq.dev/halogen/widgets.Chart
---

A chart plots labelled values or coordinates and offers the same figures in a table under **Show the data**.

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/2]{meta='preview="A bar chart of orders on Mon, Tue and Wed, at 12, 9 and 15."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/2]{meta='title="admin/widgets/charts.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Chart type | `ChartWidget::new` | `widgets.NewChart` | Takes a `ChartType`. |
| Categories | `line`, `bar`, `area` | `NewLineChart`, `NewBarChart`, `NewAreaChart` | Plots one value per label for each series. |
| Slices | `pie`, `doughnut`, `polar_area` | `NewPieChart`, `NewDoughnutChart`, `NewPolarAreaChart` | Draws only the first dataset. |
| Radar | `radar` | `NewRadarChart` | Draws one spoke per label. |
| Points | `scatter`, `Dataset::points` | `NewScatterChart`, `NewPointsDataset` | Plots pairs of coordinates. |
| Bubbles | `bubble`, `Dataset::bubbles` | `NewBubbleChart`, `NewBubblesDataset` | Adds size as a third value. |
| Categories and series | `labels`, `dataset`, `Dataset::new` | `Labels`, `Dataset`, `NewDataset` | Matches values to labels in order. |
| Series color | `color` | `Color` | Overrides the palette for one dataset. |
| Time series | `trend` | `Trend` | Adds a dataset over [time intervals](#trends). |
| Groups | `partition` | `Partition` | Adds a dataset over [groups](#partitions). |
| Layout | `stacked`, `horizontal` | `Stacked`, `Horizontal` | Stacks series or turns bars sideways. |
| Line shape | `curve` | `Curve` | Selects linear (default), smooth or stepped lines. |
| Values | `y_axis` | `YAxis` | Formats ticks, tooltips and table values. |
| Locale | `locale` | `Locale` | Sets a BCP 47 locale for dates and numbers. |
| Height | `max_height` | `MaxHeight` | Caps the drawing in pixels. |
| Collapse | `collapsible` | `Collapsible` | Lets users hide the drawing and table. |
| Empty chart | `empty_state` | `EmptyState` | Replaces **No data to show.** Zero counts as data. |
| Filter | `filter` | `Filter` | Offers a choice above this chart. |

## Compare series or plot coordinates

Align orders and returns by month.

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/5]{meta='preview="A line chart with a legend. From October to December, orders rise from 210 to 244 to 301. Returns are 9, 12 and 11."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/5]{meta='title="admin/widgets/charts.go"'}

For price against units sold, supply points without category labels.

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/4]{meta='preview="A scatter chart of two products, one priced at 49 with 120 units sold and one at 199 with 31."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/4]{meta='title="admin/widgets/charts.go"'}

### Format the values and set the height

:rust[`NumberFormat`]:go[`schema.NumberFormat`] accepts currency, decimal places, a divisor and compact notation. Its locale overrides the chart's for numbers.

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/9]

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/9]{meta='title="admin/widgets/charts.go"'}

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/10]

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/10]{meta='title="admin/widgets/charts.go"'}

### Explain an empty chart

Use a [custom empty state](stats.md#offer-a-first-order) when the viewer can supply the missing data.

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/11]{meta='preview="An empty chart card with a box icon, the heading Nothing sold yet and the line Units show here once an order holds the product."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/11]{meta='title="admin/widgets/charts.go"'}

## Trends

Start :rust[`Trend::of`]:go[`widgets.NewTrend`] with a [scoped query](index.md#write-a-widget) and date column. Trends and partitions finish with :rust[`count` or a numeric column aggregate (`sum`, `avg`, `min`, `max`).]:go[`Count` or a numeric column aggregate (`Sum`, `Avg`, `Min`, `Max`).]

::include[../../rust/examples/shop/src/admin/widgets/revenue_per_week.rs#widgets/charts/1]{meta='title="src/admin/widgets/revenue_per_week.rs"'}

::include[../../go/examples/shop/admin/widgets/revenue_per_week.go#widgets/charts/1]{meta='title="admin/widgets/revenue_per_week.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Interval | `per` | `Per` | Groups by minute, hour, day (default), week, month or year. |
| Recent intervals | `last` | `Last` | Includes the current interval. Defaults to 30. |
| Dates | `between` | `Between` | Includes both dates in either order. |
| Week start | `first_day_of_week` | `FirstDayOfWeek` | Changes the Monday default. |

Each trend runs one aggregate query. Missing intervals yield zero. The table marks an unfinished interval **so far**. Timestamps group in UTC. Hour and minute labels use the viewer's time zone.

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/6]

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/6]{meta='title="admin/widgets/charts.go"'}

Each trend or partition replaces the labels. Use matching periods when stacking countries.

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/7]

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/7]{meta='title="admin/widgets/charts.go"'}

## Partitions

:::rust
`Partition::of` groups booleans or values with `HasOptions`.
:::

:::go
`widgets.NewValuesPartition` groups booleans directly. Supply `Options` or `EnumOptions` for other values.
:::

Absent choices keep their position with zero. **Other** combines unmatched values and those beyond the first 49 when their aggregate is nonzero.

::include[../../rust/examples/shop/src/admin/widgets/orders_by_status.rs#widgets/charts/3]{meta='title="src/admin/widgets/orders_by_status.rs"'}

::include[../../go/examples/shop/admin/widgets/orders_by_status.go#widgets/charts/3]{meta='title="admin/widgets/orders_by_status.go"'}

For product names, use :rust[`Partition::of` on the foreign key and `labels`]:go[`widgets.NewPartition` on the belongs-to relationship and `Labels`] with a related text column. Groups sort by label and omit unmatched records.

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/8]{meta='title="src/admin/widgets/units_by_product.rs"'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/units_by_product.go#widgets/charts/8]{meta='title="admin/widgets/units_by_product.go"'}

## Filter one chart

Read the selection with :rust[`context.chart_filter` on a `ChartFilter` enum]:go[`c.ChartFilter` on labelled options]. Missing or unknown choices use :rust[the enum’s default]:go[the first option]. Pass the selection to :rust[`filter`]:go[`Filter` along with all options]. Changing it reloads only this chart and keeps the choice in the URL, such as `revenue[filter]=year`.

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/12]{meta='title="src/admin/widgets/revenue.rs"'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/revenue.go#widgets/charts/12]{meta='title="admin/widgets/revenue.go"'}
