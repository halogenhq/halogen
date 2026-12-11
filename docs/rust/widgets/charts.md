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

`ChartWidget` plots datasets and offers the same values as a table through **Show the data**.

## Usage

Compute a scoped trend in `Widget::content`, then give it to the chart:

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

Charts load data and drawing code when visible unless registered as eager. The drawing is hidden from assistive technology, which reads the data table.

**Binds to:** labelled numeric datasets, coordinate points, or aggregate queries over model columns.

**Compiles only on:** numeric columns for numeric aggregates, date/time columns for trends, and the related model's text column for partition labels. Chart filters implement `ChartFilter`, supplied by the required option, default and serialization traits.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Chart kinds](#chart-kinds) | `new`, named constructors | `ChartType`; no argument | Chooses a drawing. |
| [Category data](#category-data) | `labels`, `dataset` | labels; `Dataset` | Supplies series. |
| [Trends](#trends) | `trend` | label, `&[TrendValue]` | Adds time buckets. |
| [Partitions](#partitions) | `partition` | label, `&[PartitionValue]` | Adds labelled groups. |
| [Stacking and direction](#stacking-and-direction) | `stacked`, `horizontal` | no argument | Stacks series or turns bars sideways. |
| [Value formatting](#value-formatting) | `y_axis`, `locale` | `NumberFormat`; language tag | Formats dates and values. |
| [Drawing size and lines](#drawing-size-and-lines) | `curve`, `max_height`, `collapsible` | `Curve`; pixels; no argument | Controls interpolation, height and folding. |
| [Empty content](#empty-content) | `empty_state` | `EmptyState` | Replaces a chart without values. |
| [Chart filters](#chart-filters) | `filter` | `&F` | Offers a typed selection. |

Shared [widget options](write-a-widget.md#place-and-load-a-widget) control authorization, loading, refreshes and grid span.

## Chart kinds

`new(ChartType)` chooses a kind explicitly. Named constructors are `line`, `bar`, `area`, `pie`, `doughnut`, `radar`, `polar_area`, `scatter` and `bubble`.

Line, bar and area charts plot one value per category:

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

Pie, doughnut and polar-area charts use the first dataset, with a slice per label. Polar-area slices have equal angles and value-dependent radii:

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

Radar charts use a spoke per label and a polygon per dataset. Scatter charts use `(x, y)` points; bubbles use `(x, y, size)` values:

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

[Chart constructors](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html).

## Category data

`labels` supplies categories. `dataset` appends a `Dataset::new(label, values)` series. Use `Dataset::points` and `Dataset::bubbles` for coordinates. `Dataset::color` chooses a panel color; otherwise the chart palette assigns series colors:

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

Keep category values aligned with the label order. A later trend or partition call replaces labels while adding its dataset.

[Dataset API](https://docs.rs/halogen/latest/halogen/widgets/struct.Dataset.html).

## Trends

`Trend::count` counts rows by a date/time column. `sum`, `avg`, `min` and `max` also take a numeric value column:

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

| Method | Behaviour |
|---|---|
| `per(Interval)` | Minute, hour, day, week, month or year; default day. |
| `last(count)` | Ends at the current bucket; default 30; zero means one. |
| `between(from, to)` | Includes both boundary buckets for civil dates. |
| `first_day_of_week(day)` | Changes the weekly boundary from Monday. |

A trend runs one aggregate query and fills absent buckets with zero. Timestamp buckets use UTC. Labels follow the formatting locale; hour/minute labels use the user's time zone. The unfinished final bucket uses a lighter bar or hollow point and a “so far” table label.

Several trends need matching ranges. Each runs its own query:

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

[Trend API](https://docs.rs/halogen/latest/halogen/widgets/struct.Trend.html).

## Partitions

`Partition` groups by a foreign key and joins the related model for labels. This chart totals units sold per product:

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

`count` needs the query and foreign key; numeric aggregates also need a value column. `labels` takes the related model's text column. The query orders groups by label and excludes rows without a related record.

[Partition API](https://docs.rs/halogen/latest/halogen/widgets/struct.Partition.html).

## Appearance

### Stacking and direction

`stacked()` places dataset values on top of one another. `horizontal()` turns a bar chart sideways, leaving more space for long category labels.

[Stacking API](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.stacked).

### Value formatting

`y_axis` configures ticks, tooltips and table values. `NumberFormat` supports currency, decimal places, division, locale and compact notation:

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

`locale` sets date and value formatting with a BCP 47 tag. A number format's own locale takes precedence for values. Invalid chart locale tags panic when built.

[Value formatting API](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.y_axis).

### Drawing size and lines

Choose `Curve::Linear`, `Smooth` or `Step` for lines and areas; linear is the default. Cap height in pixels:

```rust,standalone_crate
# use app::*;
# use halogen::widgets::ChartWidget;
# fn chart() -> ChartWidget {
ChartWidget::line().max_height(240)
# }
# fn main() {}
```

`collapsible` adds a folding control. Folding hides the drawing and data disclosure but keeps the heading and controls.

[Drawing options](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.curve).

### Empty content

A chart needs labels and a dataset containing values, or at least one coordinate point. Zero values count as data. Without values, use a custom empty state instead of **No data to show.**:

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

[Empty-content API](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.empty_state).

## Chart filters

Read the selected enum through `context.chart_filter::<F>()` and pass it to the chart:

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

Derive `HasLabel`, `HasOptions`, `Default`, `Serialize` and `Deserialize` on a unit-only enum. Its serde value travels under the widget name, such as `revenue[filter]=year`. Missing or unrecognized values use the default. A change reloads this chart after writes finish.

[Filter API](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.filter).

## Testing

`widget_data::<W>().await` returns `schema::Chart` after loading deferred content. Check labels, dataset values and intervals with the [widget test kit](../testing/pages-and-widgets.md):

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

- How-to: [Write a widget](write-a-widget.md)
- How-to: [Build a dashboard](dashboards.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
