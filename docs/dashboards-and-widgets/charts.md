---
title: Chart widgets
description: Plot datasets, time trends and grouped aggregates, with typed filters and an accessible table of values.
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

`ChartWidget` displays datasets as a chart and provides the same values in a data table.

## Usage

This widget charts Shop's revenue across 16 weekly buckets, excluding cancelled orders:

```rust,standalone_crate {title="src/admin/widgets/revenue_per_week.rs"}
# use app::*;
use halogen::schema::NumberFormat;
use halogen::widgets::{ChartWidget, Context, Curve, Interval, Trend, Widget};

use crate::models::{Order, OrderStatus, User};

/// The revenue of each of the last 16 weeks.
#[derive(Widget)]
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

The chart occupies one grid column by default. Shared [widget options](write-a-widget.md#place-and-load-a-widget) control its span, authorization and loading. Charts load their data and drawing code when they scroll into view; `eager()` includes the data with the page.

**Show the data** opens the values in a table beneath the drawing. Assistive technology reads the table; the drawing is hidden from it.

## Options

| Method | Takes | Does |
|---|---|---|
| [`new`](#new) | `ChartType` | Selects a chart kind explicitly. |
| [`line`, `bar`, `area`](#line-bar-area) | | Plots values along category labels. |
| [`pie`, `doughnut`, `polar_area`](#pie-doughnut-polar_area) | | Draws slices from the first dataset. |
| [`radar`](#radar) | | Draws a polygon over labelled spokes. |
| [`scatter`, `bubble`](#scatter-bubble) | | Plots coordinates, with optional sizes. |
| [`labels`](#labels) | iterable of strings | Sets category labels. |
| [`dataset`](#dataset) | `Dataset` | Adds a series. |
| [`trend`](#trend) | label, `&[TrendValue]` | Adds time-bucketed values. |
| [`partition`](#partition) | label, `&[PartitionValue]` | Adds grouped values. |
| [`stacked`](#stacked) | | Stacks series values. |
| [`horizontal`](#horizontal) | | Turns a bar chart horizontally. |
| [`y_axis`](#y_axis) | `NumberFormat` | Formats axis, tooltip and table values. |
| [`locale`](#locale) | `&str` language tag | Overrides date and number formatting. |
| [`curve`](#curve) | `Curve` | Sets line and area interpolation. |
| [`max_height`](#max_height) | `u32` pixels | Caps drawing height. |
| [`collapsible`](#collapsible) | | Allows the chart body to fold. |
| [`empty_state`](#empty_state) | `EmptyState` | Replaces a chart without values. |
| [`filter`](#filter) | `&F` | Offers typed choices above the chart. |

## Kinds of chart

### `new`

Choose the kind with `ChartWidget::new(ChartType::Bar)`, using `halogen::schema::ChartType`. The named constructors below select the same kinds directly.

[`ChartWidget::new` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.new)

### `line`, `bar`, `area`

Plot one value per category label for each dataset. `line` joins the points, `bar` draws bars and `area` fills beneath the line.

```rust,standalone_crate {preview="A bar chart of orders on Mon, Tue and Wed, at 12, 9 and 15."}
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

Draw the first dataset as one slice per label. A doughnut leaves the center empty. Polar-area slices have equal angles and radii determined by their values. Shop uses a doughnut for its order statuses:

```rust,standalone_crate {title="src/admin/widgets/orders_by_status.rs"}
# use app::*;
use halogen::widgets::{ChartWidget, Context, Dataset, Widget};
use halogen::{HasLabel, HasOptions};
use laravel::time::ToSpan;

use crate::models::{Order, OrderStatus, User};

/// How the orders of the last 30 days stand, one slice per status.
#[derive(Widget)]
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

Assign a spoke to each label and draw one polygon per dataset.

[`ChartWidget::radar` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.radar)

### `scatter`, `bubble`

Plot `(x, y)` coordinates from `Dataset::points`. A bubble chart uses `Dataset::bubbles`, whose tuples contain `(x, y, size)`.

```rust,standalone_crate {preview="A scatter chart of two products, one priced at 49 with 120 units sold and one at 199 with 31."}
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

Set the category labels used by axes, radar spokes or slices. Scatter and bubble charts use coordinates instead.

[`labels` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.labels)

### `dataset`

Add a series built with `Dataset::new(label, values)`, with one value per category label. `Dataset::color` assigns a panel color. Otherwise series use the chart palette in order, with at least 3:1 contrast against light and dark cards.

```rust,standalone_crate {preview="A line chart from Oct to Dec with a blue Orders line that climbs from 210 to 301, a red Returns line along the bottom, and a legend."}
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

Add a [trend](#trends) as a series and replace the chart's labels with its bucket starts. Use matching ranges when adding several trends, so each series aligns with the labels.

Labels use the formatting locale: day and week buckets show their starting date, months show month and year, and years show the year. Hour and minute labels use the user's [time zone](../panels/time-zones.md). Calendar-date labels retain their named day.

The final bucket, when still in progress, appears as a lighter bar or hollow point. The table marks it “so far”.

[`trend` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.trend)

### `partition`

Add a [partition](#partitions) as a series and replace the chart's labels with its group labels.

[`partition` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.partition)

## Trends

`Trend` aggregates a query into time buckets. This example counts customer signups by month:

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{Context, ChartWidget, Interval, Trend, Widget};
# use crate::models::{Customer, User};
# #[derive(Widget)]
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

| Method | Effect |
|---|---|
| `Trend::count(query, date)` | Counts rows in each bucket. |
| `Trend::sum(query, date, column)`, `avg`, `min`, `max` | Aggregates a numeric column in each bucket. |
| `per(interval)` | Chooses `Minute`, `Hour`, `Day`, `Week`, `Month` or `Year`; defaults to `Day`. |
| `last(count)` | Includes that many buckets ending with the current bucket; defaults to 30 and treats zero as one. |
| `between(from, to)` | Includes every bucket from the one containing `from` through the one containing `to`, both `civil::Date`. |
| `first_day_of_week(day)` | Sets the weekly boundary; defaults to Monday. |

Awaiting a trend runs one aggregate query. Missing buckets receive `0`, keeping the labels evenly spaced. Buckets use UTC timestamps and have the same semantics on PostgreSQL, MySQL, MariaDB and SQLite.

Each `TrendValue` contains `start`, `interval`, `aggregate` and `partial`. Values can also supply a stat's [sparkline](stats.md#chart). Several queries can supply a stacked chart:

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{Context, ChartWidget, Interval, Trend, Widget};
# use crate::models::{Customer, User};
# #[derive(Widget)]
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

Each trend runs its own query.

[`Trend` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Trend.html)

## Partitions

`Partition` groups rows by a foreign key and joins the related model to label each group. This chart totals units sold per product:

```rust,standalone_crate {title="src/admin/widgets/units_by_product.rs"}
# use app::*;
use halogen::widgets::{ChartWidget, Context, Partition, Widget};

use crate::models::{OrderItem, Product, User};

/// The units of each product that the shop has sold.
#[derive(Widget)]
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

`Partition::count(query, foreign_key)` counts rows. `sum`, `avg`, `min` and `max` also take a numeric value column after the foreign key. `labels` requires a text column from the related model; a column from another model fails to compile.

The aggregate uses one grouped query. Groups are ordered by label, and rows without a related record are excluded. Each `PartitionValue` contains `label` and `aggregate`.

[`Partition` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Partition.html)

## Look

### `stacked`

Stack dataset values to show their contribution to a combined total.

[`stacked` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.stacked)

### `horizontal`

Draw horizontal bars with labels down the side. This applies to bar charts and gives long labels more room.

[`horizontal` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.horizontal)

### `y_axis`

Set a `halogen::schema::NumberFormat` for value-axis ticks, tooltips and table values. Its fields include `currency`, `decimal_places`, `divide_by`, `locale` and `compact`.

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

### `locale`

Set the chart's date and number formatting with a BCP 47 language tag, such as `"vi-VN"`. Without it, the chart uses the page's formatting locale. A `y_axis` format with its own `locale` takes precedence for values. Invalid tags panic when the chart is built.

[`locale` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.locale)

### `curve`

Choose `Curve::Linear`, `Curve::Smooth` or `Curve::Step` for lines and areas. The default is `Linear`.

[`curve` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.curve)

### `max_height`

Cap the drawing height in pixels. This does not enlarge a drawing beyond its normal height.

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

Add a button that folds and unfolds the chart body. Folding hides both the drawing and its data disclosure; the heading and controls remain visible.

[`collapsible` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.collapsible)

### `empty_state`

Replace a chart without values with an `EmptyState`, configured like a [stats overview's empty state](stats.md#empty_state). Without one, the chart displays “No data to show.”

A labelled chart needs at least one label and one dataset containing values. Scatter and bubble charts need at least one point. Zero-valued data still counts as data.

```rust,standalone_crate {preview="An empty chart card with a box icon, the heading Nothing sold yet and the line Units show here once an order holds the product."}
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

Offer a typed choice above the chart. Define a unit-only enum deriving `HasLabel`, `HasOptions`, `Default`, `Serialize` and `Deserialize`. Read the selection with `context.chart_filter::<F>()`, then pass it to `filter`:

```rust,standalone_crate {title="src/admin/widgets/revenue.rs"}
# use app::*;
use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};
use serde::{Deserialize, Serialize};

use crate::models::{Order, User};

/// The revenue of each week of the last quarter, or each month of the last year.
#[derive(Widget)]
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

The URL stores the serde value under the widget name, such as `revenue[filter]=year`. Changing the selection reloads only this chart, after any save finishes. Missing or unrecognized values use the enum's default. A type missing the required traits fails to compile with `` `Period` can't filter a chart ``.

[`filter` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.filter)

## Testing

Read chart data with `widget_data::<W>().await`. It loads deferred content and returns `schema::Chart`, including `chart_type`, `labels`, `datasets` and `interval`. [Test pages, dashboards and widgets](../testing/pages-and-widgets.md) covers the assertions.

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
