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

Compute a scoped trend in `Widget::content` and give it to the chart:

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

A chart loads its data and its drawing code as it scrolls into view, unless it's registered as eager. The drawing is hidden from assistive technology, which reads the data table instead.

**Binds to:** labelled numeric datasets, coordinate points, or aggregate queries over model columns.

**Compiles only on:** numeric columns for numeric aggregates, date and time columns for trends, and the related model's text column for a partition's labels. A chart filter implements `ChartFilter`, which the derives that [Chart filters](#chart-filters) lists supply.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Chart kinds](#chart-kinds) | `new`, named constructors | `ChartType`; no argument | Chooses the drawing. |
| [Category data](#category-data) | `labels`, `dataset` | labels; `Dataset` | Supplies the series. |
| [Trends](#trends) | `trend` | label, `&[TrendValue]` | Adds a series of time buckets. |
| [Partitions](#partitions) | `partition` | label, `&[PartitionValue]` | Adds a series of labelled groups. |
| [Stacking and direction](#stacking-and-direction) | `stacked`, `horizontal` | no argument | Stacks the series or turns bars sideways. |
| [Value formatting](#value-formatting) | `y_axis`, `locale` | `NumberFormat`; language tag | Formats the dates and the values. |
| [Drawing size and lines](#drawing-size-and-lines) | `curve`, `max_height`, `collapsible` | `Curve`; pixels; no argument | Sets the line's shape, the height and folding. |
| [Empty content](#empty-content) | `empty_state` | `EmptyState` | Replaces a chart without values. |
| [Chart filters](#chart-filters) | `filter` | `&F` | Offers a typed selection above the chart. |

The shared [widget options](write-a-widget.md#place-and-load-a-widget) cover authorization, loading, refreshes and the grid span.

## Chart kinds

`new(ChartType)` chooses the kind, and the named constructors are `line`, `bar`, `area`, `pie`, `doughnut`, `radar`, `polar_area`, `scatter` and `bubble`.

A line, bar or area chart plots one value per category:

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

A pie, doughnut or polar-area chart draws its first dataset, a slice per label. A polar-area chart's slices have equal angles and radii by their values:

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

A radar chart draws a spoke per label and a polygon per dataset. A scatter chart takes `(x, y)` points, and a bubble chart `(x, y, size)` values:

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

`labels` supplies the categories, and `dataset` adds a series, `Dataset::new(label, values)`. `Dataset::points` and `Dataset::bubbles` take coordinates. `Dataset::color` gives the series a panel color, and the chart's palette colors the others:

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

A series' values follow the labels' order. A later `trend` or `partition` replaces the labels as it adds its dataset.

[Dataset API](https://docs.rs/halogen/latest/halogen/widgets/struct.Dataset.html).

## Trends

`Trend::count` counts rows by a date or time column, and `sum`, `avg`, `min` and `max` also take a numeric column to compute over:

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
| `per(Interval)` | Minute, hour, day, week, month or year; a day by default. |
| `last(count)` | Ends at the current bucket; 30 by default, and zero counts as one. |
| `between(from, to)` | Includes the buckets of both civil dates. |
| `first_day_of_week(day)` | Moves a week's first day from Monday. |

A trend runs one aggregate query and fills the buckets without rows with zero. Timestamp buckets are in UTC. The labels follow the formatting locale, and an hour's or a minute's label is in the user's time zone. The bucket still in progress shows as a lighter bar or a hollow point, and the table labels it “so far”.

An average of a `Decimal` column, such as `Order::total`, reads each bucket's sum and count of values, and divides them as decimals. A week adds up its days' sums and counts before it divides once, so no day's rounding carries into the week. Each bucket's `aggregate` is then the `f64` that the chart plots.

Each trend runs its own query, so trends drawn together need the same range:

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

`Partition` groups rows by a foreign key and joins the related model for the groups' labels. This chart totals the units sold of each product:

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

`count` takes the query and the foreign key, and the numeric aggregates also take the column they compute over. `labels` takes the related model's text column. The groups are ordered by their labels, and rows without a related record are left out. An average of a `Decimal` column divides each group's sum by its count of values as decimals, as a trend's does.

[Partition API](https://docs.rs/halogen/latest/halogen/widgets/struct.Partition.html).

## Appearance

### Stacking and direction

`stacked()` stacks the datasets' values on one another. `horizontal()` turns a bar chart sideways, which leaves room for long category labels.

[Stacking API](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.stacked).

### Value formatting

`y_axis` formats the ticks, the tooltips and the table's values. A `NumberFormat` takes a currency, decimal places, a divisor, a locale and compact notation:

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

`locale` sets the formatting of dates and values with a BCP 47 tag, and a number format's own locale wins for values. A chart locale of another shape panics as the chart is built.

[Value formatting API](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.y_axis).

### Drawing size and lines

`curve` takes `Curve::Linear`, `Smooth` or `Step` for lines and areas, linear by default. `max_height` caps the drawing's height in pixels:

```rust,standalone_crate
# use app::*;
# use halogen::widgets::ChartWidget;
# fn chart() -> ChartWidget {
ChartWidget::line().max_height(240)
# }
# fn main() {}
```

`collapsible` adds a control that folds the chart. Folding hides the drawing and the data table, and keeps the heading and the controls.

[Drawing options](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.curve).

### Empty content

A chart needs labels and a dataset with values, or at least one coordinate point, and a value of zero counts. A chart without values shows **No data to show.**, or its own empty state:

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

`context.chart_filter::<F>()` reads the selected value of an enum, and `filter` gives the enum to the chart, which offers its options:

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

The enum is unit-only and derives `HasLabel`, `HasOptions`, `Default`, `Serialize` and `Deserialize`. Its serde value travels under the widget's name, as `revenue[filter]=year`, and a missing or unknown value reads as the default. Choosing another option reloads the chart once the panel's writes have finished.

[Filter API](https://docs.rs/halogen/latest/halogen/widgets/struct.ChartWidget.html#method.filter).

## Testing

`widget_data::<W>().await` loads the widget's deferred content and returns its `schema::Chart`. Check its labels, its datasets' values and its intervals with the [widget test kit](../testing/pages-and-widgets.md):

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
- Reference: [Stats widgets](stats.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
