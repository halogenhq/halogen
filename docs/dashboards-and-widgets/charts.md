---
title: Chart widgets
description: A widget that draws a line, bar, area, pie, doughnut, polar area, radar, scatter or bubble chart from trends and partitions of the user's records.
type: reference
related:
  - dashboards-and-widgets/write-a-widget
  - dashboards-and-widgets/stats
  - dashboards-and-widgets/dashboards
  - testing/pages-and-widgets
prerequisites:
  - dashboards-and-widgets
filament: ChartWidget
---

`ChartWidget` is a widget's content that draws one or more datasets as a chart, with the same values in a table beneath it.

## Usage

Shop's home page charts the revenue of each of the last 16 weeks:

```rust,standalone_crate {title="src/admin/widgets/revenue_per_week.rs"}
# use app::*;
use halogen::schema::NumberFormat;
use halogen::widgets::{ChartWidget, Context, Curve, Interval, Trend, Widget};

use crate::models::{Order, OrderStatus, User};

/// The revenue of each of the last 16 weeks.
pub struct RevenuePerWeek;

impl Widget for RevenuePerWeek {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Revenue per week");
    const DESCRIPTION: Option<&'static str> =
        Some("The last 16 weeks, cancelled orders excluded.");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let paid = context
            .scope::<Order>(Order::query())
            .filter(Order::status.ne(OrderStatus::Cancelled));
        let weeks = Trend::sum(paid, Order::placed_at, Order::total)
            .per(Interval::Week)
            .last(16)
            .await?;
        Ok(ChartWidget::area()
            .trend("Revenue", &weeks)
            .curve(Curve::Smooth)
            .y_axis(NumberFormat {
                currency: Some("USD".into()),
                decimal_places: Some(0),
                ..NumberFormat::default()
            }))
    }
}
# fn main() {}
```

A chart asks for its data once it scrolls into view rather than right after the page renders, and its drawing code loads along with the data. A chart below the fold costs neither a query nor a download until the user reaches it, unless the widget is [`eager()`](write-a-widget.md#place-and-load-a-widget). It covers one column of the dashboard's grid unless its `column_span` says otherwise.

Under the drawing, **Show the data** opens the chart's values as a table. Assistive technology reads that table, since the drawing is hidden from it. A chart with no values says "No data to show." unless it has an [`empty_state`](#empty_state).

## Options

| Method | Takes | Does |
|---|---|---|
| [`line`](#line-bar-area), [`bar`](#line-bar-area), [`area`](#line-bar-area) | | A chart of values along its labels |
| [`pie`](#pie-doughnut-polar_area), [`doughnut`](#pie-doughnut-polar_area), [`polar_area`](#pie-doughnut-polar_area) | | Slices of the first dataset |
| [`radar`](#radar) | | A spoke for each label |
| [`scatter`](#scatter-bubble), [`bubble`](#scatter-bubble) | | Points of datasets |
| [`trend`](#trend) | label, `&[TrendValue]` | Adds a trend as a dataset, with its buckets as labels |
| [`partition`](#partition) | label, `&[PartitionValue]` | Adds a partition as a dataset, with its groups as labels |
| [`labels`](#labels) | `IntoIterator<Item = impl Into<String>>` | The chart's labels |
| [`dataset`](#dataset) | `Dataset` | Adds a dataset |
| [`stacked`](#stacked) | | Stacks the datasets |
| [`horizontal`](#horizontal) | | Lays a bar chart on its side |
| [`y_axis`](#y_axis) | `NumberFormat` | Formats the values |
| [`curve`](#curve) | `Curve` | How a line or an area joins its values |
| [`max_height`](#max_height) | `u32` pixels | Caps the drawing's height |
| [`collapsible`](#collapsible) | | Lets the viewer fold the drawing |
| [`empty_state`](#empty_state) | `EmptyState` | Shows when the chart has no values |
| [`filter`](#filter) | `&F` | Offers a choice above the chart |

The widget's own options, such as who sees it and when it loads, are in [Write a widget](write-a-widget.md#place-and-load-a-widget).

## Kinds of chart

### `line`, `bar`, `area`

Draw each dataset's values along the chart's `labels`, a value for each label.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{ChartWidget, Dataset};
# fn chart() -> ChartWidget {
ChartWidget::bar()
    .labels(["Mon", "Tue", "Wed"])
    .dataset(Dataset::new("Orders", [12.0, 9.0, 15.0]))
# }
# fn main() {}
```

[`ChartWidget::bar` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.bar)

### `pie`, `doughnut`, `polar_area` [#pie-doughnut-polar_area]

Draw the first dataset as slices, one for each label. A polar area's slices share the circle equally, and each reaches as far out as its value. Shop's home page shows the month's orders by status as a doughnut:

```rust,standalone_crate {title="src/admin/widgets/orders_by_status.rs"}
# use app::*;
use halogen::widgets::{ChartWidget, Context, Dataset, Widget};
use halogen::{HasLabel, HasOptions};
use laravel::time::ToSpan;

use crate::models::{Order, OrderStatus, User};

/// How the orders of the last 30 days stand, one slice per status.
pub struct OrdersByStatus;

impl Widget for OrdersByStatus {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Orders by status");
    const DESCRIPTION: Option<&'static str> = Some("Placed in the last 30 days.");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let since = laravel::now() - 30.days();
        let mut counts = Vec::new();
        for status in OrderStatus::VALUES {
            let count = context
                .scope::<Order>(Order::query())
                .filter(Order::placed_at.ge(&since))
                .filter(Order::status.eq(*status))
                .count()
                .await?;
            counts.push(count as f64);
        }
        Ok(ChartWidget::doughnut()
            .labels(OrderStatus::VALUES.iter().map(HasLabel::label))
            .dataset(Dataset::new("Orders", counts)))
    }
}
# fn main() {}
```

[`ChartWidget::doughnut` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.doughnut)

### `radar`

Draws each dataset's values around a center, a spoke for each label, and a polygon for each dataset.

[`ChartWidget::radar` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.radar)

### `scatter`, `bubble`

Draw the points of their datasets. A scatter chart's datasets come from `Dataset::points`, each point `(x, y)`, and a bubble chart's from `Dataset::bubbles`, each `(x, y, size)`:

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{ChartWidget, Dataset};
# fn chart() -> ChartWidget {
// Each product: its price, and the units sold last month.
ChartWidget::scatter()
    .dataset(Dataset::points("Products", [(49.0, 120.0), (199.0, 31.0)]))
# }
# fn main() {}
```

[`ChartWidget::scatter` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.scatter)

## Data

### `labels`

The labels of the values: along the axis, around a radar, or of the slices.

[`labels` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.labels)

### `dataset`

Adds a `Dataset`: a label and its values, one for each of the chart's labels. `Dataset::color` gives it one of the panel's colors. The datasets without one take the colors of the panel's chart palette in turn, each with a contrast of at least 3:1 against a card in light and in dark mode.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{ChartWidget, Dataset};
# use halogen::Color;
# fn chart() -> ChartWidget {
ChartWidget::line()
    .labels(["Oct", "Nov", "Dec"])
    .dataset(Dataset::new("Orders", [210.0, 244.0, 301.0]).color(Color::Primary))
    .dataset(Dataset::new("Returns", [9.0, 12.0, 11.0]).color(Color::Danger))
# }
# fn main() {}
```

[`Dataset` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Dataset.html)

### `trend`

Adds a [trend's](#trends) values as a dataset, and its buckets as the chart's labels. The renderer writes each bucket in the page's locale: a day or a week by its first day, as "Nov 30", a month as "Dec 2026", a year as "2026", and an hour or a minute in the user's [time zone](../panels/time-zones.md). The bucket still under way, such as the current week, shows as a lighter bar or a hollow point, and as "Nov 30, 2026 (so far)" in the table, so that a week cut short doesn't read as a drop.

[`trend` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.trend)

### `partition`

Adds a [partition's](#partitions) values as a dataset, and its groups' labels as the chart's labels.

[`partition` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.partition)

## Trends

A `Trend` aggregates a model's records for each bucket of a date column, in one query that `.await` runs:

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{Context, ChartWidget, Interval, Trend, Widget};
# use crate::models::{Customer, User};
# struct W;
# impl Widget for W {
#     type User = User;
#     type Filters = ();
#     type Content = ChartWidget;
#     async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
let customers = context.scope::<Customer>(Customer::query());
let months = Trend::count(customers, Customer::created_at)
    .per(Interval::Month)
    .last(12)
    .await?;
Ok(ChartWidget::bar().trend("New customers", &months))
#     }
# }
# fn main() {}
```

| Method | Does |
|---|---|
| `Trend::count(query, date)` | Counts the rows of each bucket. |
| `Trend::sum(query, date, column)`, `avg`, `min`, `max` | Aggregates a number column over each bucket's rows. |
| `per(Interval::Week)` | The bucket: `Minute`, `Hour`, `Day`, `Week`, `Month` or `Year`. A day unless set. |
| `last(8)` | The last eight buckets, the current one included. The last 30 unless set. |
| `between(from, to)` | The buckets from the one of `from` to the one of `to`, both `civil::Date`, both included. |
| `week_starts_on(Weekday::Sunday)` | Starts each week on that day, Monday unless set, as ISO 8601 weeks do. |

Every bucket of the range has a value, `0` when it holds no rows, so the chart's labels are evenly spaced. The buckets follow the date column's time in UTC, as Laravel for Rust stores it, and a trend reads the same on PostgreSQL, MySQL, MariaDB and SQLite.

Each `TrendValue` holds the bucket's `start`, its `interval`, its `aggregate` and whether it is `partial`, still under way. Its values also feed a stat's [sparkline](stats.md#chart).

Several trends over one range stack into one chart, such as the new customers from each of two countries:

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{Context, ChartWidget, Interval, Trend, Widget};
# use crate::models::{Customer, User};
# struct W;
# impl Widget for W {
#     type User = User;
#     type Filters = ();
#     type Content = ChartWidget;
#     async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
let mut chart = ChartWidget::bar().stacked();
for country in ["Germany", "France"] {
    let customers = context
        .scope::<Customer>(Customer::query())
        .filter(Customer::country.eq(country));
    let weeks = Trend::count(customers, Customer::created_at)
        .per(Interval::Week)
        .last(8)
        .await?;
    chart = chart.trend(country, &weeks);
}
Ok(chart)
#     }
# }
# fn main() {}
```

Each trend is a query of its own.

[`Trend` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Trend.html)

## Partitions

A `Partition` aggregates a model's records for each related record, in one `GROUP BY` that joins the related model for the groups' labels. This chart sums the units sold of each product:

```rust,standalone_crate {title="src/admin/widgets/units_by_product.rs"}
# use app::*;
use halogen::widgets::{ChartWidget, Context, Partition, Widget};

use crate::models::{OrderItem, Product, User};

/// The units of each product that the shop has sold.
pub struct UnitsByProduct;

impl Widget for UnitsByProduct {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Units sold");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let items = context.scope::<OrderItem>(OrderItem::query());
        let products = Partition::sum(items, OrderItem::product_id, OrderItem::quantity)
            .labels(Product::name)
            .await?;
        Ok(ChartWidget::bar().horizontal().partition("Units", &products))
    }
}
# fn main() {}
```

`Partition::count(query, column)` counts the rows of each group, and `sum`, `avg`, `min` and `max` take the column to aggregate after the foreign key. It groups by a foreign key, the column that a relationship select writes. `labels` takes a text column of the model whose key that column holds, so a label from any other model fails to compile. The groups come in their labels' order, and a row with no related record is left out. Each `PartitionValue` holds the group's `label` and its `aggregate`.

[`Partition` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Partition.html)

## Look

### `stacked`

Stacks the datasets' values on one another, as the parts of a whole, rather than side by side.

[`stacked` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.stacked)

### `horizontal`

Lays a bar chart on its side, with the labels down the side and the bars across, which suits long labels such as product names.

[`horizontal` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.horizontal)

### `y_axis`

Writes the numbers of the value axis, and the values in the tooltip and the table, with a `halogen::schema::NumberFormat`: its `currency`, `decimal_places`, `divide_by`, `locale` and `compact` form, as "1.2K".

```rust,standalone_crate
# use app::*;
# use halogen::widgets::ChartWidget;
use halogen::schema::NumberFormat;

# fn chart() -> ChartWidget {
ChartWidget::bar().y_axis(NumberFormat {
    currency: Some("USD".into()),
    compact: true,
    ..NumberFormat::default()
})
# }
# fn main() {}
```

[`y_axis` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.y_axis)

### `curve`

How a line or an area joins its values: `Curve::Linear`, straight, unless set, `Curve::Smooth` or `Curve::Step`. Straight lines suit counts, since a curve suggests values in between that never happened.

[`curve` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.curve)

### `max_height`

Keeps the drawing from growing taller than that many pixels.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::ChartWidget;
# fn chart() -> ChartWidget {
ChartWidget::line().max_height(240)
# }
# fn main() {}
```

[`max_height` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.max_height)

### `collapsible`

Lets the viewer fold the drawing under the chart's heading, leaving its table of values, and unfold it again.

[`collapsible` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.collapsible)

### `empty_state`

Shows in place of a chart without values, as a [stats overview's](stats.md#empty_state) does.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{ChartWidget, EmptyState};
# use halogen::Icon;
# fn chart() -> ChartWidget {
ChartWidget::bar().empty_state(
    EmptyState::new("Nothing sold yet")
        .description("Units show here once an order holds the product.")
        .icon(Icon::Package),
)
# }
# fn main() {}
```

[`empty_state` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.empty_state)

## A chart's filter

### `filter`

Offers a choice above the drawing, such as how far back the chart goes. The choices are a type of yours: a unit-only enum that derives `HasLabel`, `HasOptions`, `Serialize` and `Deserialize`, and has a `Default`. `context.chart_filter::<F>()` reads the option the viewer picked, or the default when they picked none or one the type lacks, and `filter(&picked)` offers the options with that one picked:

```rust,standalone_crate {title="src/admin/widgets/revenue.rs"}
# use app::*;
use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};
use serde::{Deserialize, Serialize};

use crate::models::{Order, User};

/// The revenue of each week of the last quarter, or each month of the last year.
pub struct Revenue;

/// How far back the revenue goes.
#[derive(
    Clone, Copy, Default, Serialize, Deserialize, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Period {
    #[default]
    #[label("Last 13 weeks")]
    Quarter,
    #[label("Last 12 months")]
    Year,
}

impl Widget for Revenue {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Revenue");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let period = context.chart_filter::<Period>();
        let orders = context.scope::<Order>(Order::query());
        let revenue = Trend::sum(orders, Order::placed_at, Order::total);
        let buckets = match period {
            Period::Quarter => revenue.per(Interval::Week).last(13),
            Period::Year => revenue.per(Interval::Month).last(12),
        }
        .await?;
        Ok(ChartWidget::line().trend("Revenue", &buckets).filter(&period))
    }
}
# fn main() {}
```

The query string carries the pick under the widget's name, as `revenue[filter]=year`, in the option's serde name. Picking another option reloads that chart alone, once any save in flight has finished. A type that lacks one of the traits fails to compile with `` `Period` can't filter a chart ``.

[`filter` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.filter)

## Testing

`widget_data::<W>()` reads a chart's data as a `schema::Chart`, with its `chart_type`, `labels`, `datasets` and `interval`, loading it as the browser would. [Test pages, dashboards and widgets](../testing/pages-and-widgets.md) covers the rest.

```rust,no_run,test_harness {title="tests/dashboard.rs"}
use app::admin::widgets::RevenuePerWeek;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_revenue_covers_sixteen_weeks(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let page = app.get("/admin").acting_as(&admin).await.assert_ok().assert_halogen();
    let chart = page.widget_data::<RevenuePerWeek>().await;
    assert_eq!(chart.labels.len(), 16);
    Ok(())
}
```

## See also

- Guide: [Write a widget](write-a-widget.md)
- Reference: [Stats widgets](stats.md)
- Guide: [Build a dashboard](dashboards.md#filter-the-widgets)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
