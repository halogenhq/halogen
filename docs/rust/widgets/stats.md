---
title: Stats widgets
description: Display scoped counts and aggregates with comparisons, sparklines, formatting and links to the measured records.
type: reference
related:
  - widgets/write-a-widget
  - widgets/charts
  - testing/pages-and-widgets
prerequisites:
  - widgets
filament: StatsOverviewWidget
---

`StatsOverviewWidget` arranges labelled figures as cards with optional comparisons, descriptions and sparklines.

## Usage

Build the aggregates in the widget's content function, over scoped queries:

```rust,standalone_crate {title="src/admin/widgets/shop_overview.rs"}
# use app::*;
use halogen::widgets::{Context, Interval, Stat, StatsOverviewWidget, Trend, Widget};
use halogen::{Color, Icon};

use crate::models::{Order, OrderStatus, User};

/// The last 30 days' revenue and orders, against the 30 days before.
#[derive(Widget)]
pub struct ShopOverview;

impl Widget for ShopOverview {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let paid = || {
            context
                .scope::<Order>(Order::query())
                .filter(Order::status.ne(OrderStatus::Cancelled))
        };
        let revenue = Trend::sum(paid(), Order::placed_at, Order::total)
            .per(Interval::Day)
            .last(30)
            .await?;

        Ok(StatsOverviewWidget::new([
            Stat::sum(Order::total)
                .query(paid())
                .label("Revenue")
                .compare_previous(Order::placed_at, 30)
                .await?
                .money("USD")
                .icon(Icon::DollarSign)
                .chart_color(Color::Success)
                .chart(revenue.iter().map(|day| day.aggregate)),
            Stat::count::<Order>()
                .query(paid())
                .label("New orders")
                .compare_previous(Order::placed_at, 30)
                .await?
                .icon(Icon::ShoppingCart),
        ]))
    }
}
# fn main() {}
```

Configure the aggregate before you await it. Awaiting it gives a `Stat`, whose methods configure how the card looks. Numbers follow the page's locale, text that you supply stays text, and a missing value shows as an em dash.

**Binds to:** model queries for counts and aggregates; JSON-compatible values that you supply to `Stat::new`.

**Compiles only on:** numeric columns, optional ones included, for sums, averages, minima and maxima. A period comparison needs a date or timestamp column.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Cards](#cards) | `StatsOverviewWidget::new` | iterable of `Stat` | Sets the cards and their order. |
| [Empty content](#empty-content) | `empty_state` | `EmptyState` | Replaces an overview without stats. |
| [Supplied values](#supplied-values) | `Stat::new` | label, value | Shows your application's data. |
| [Counts](#counts) | `Stat::count` | model type | Counts records. |
| [Numeric aggregates](#numeric-aggregates) | `sum`, `avg`, `min`, `max` | numeric column | Computes a value over a column. |
| [Record scope](#record-scope) | `query` | model query | Chooses the records that the aggregate reads. |
| [Labels](#labels) | `label` | text | Replaces the aggregate's label. |
| [Period comparisons](#period-comparisons) | `compare_previous` | date column, days | Compares two consecutive periods. |
| [Money](#money) | `money` | currency code | Formats the value as an amount. |
| [Locale](#locale) | `locale` | language tag | Overrides the value's formatting. |
| [Icons](#icons) | `icon` | `Icon` | Adds an icon beside the label. |
| [Descriptions](#descriptions) | `description`, `description_icon` | text; `Icon` | Adds supporting text and its icon. |
| [Sparklines](#sparklines) | `chart` | iterable of `f64` | Plots a sequence under the value. |
| [Colors](#colors) | `color`, `description_color`, `chart_color` | `Color` | Colors the description and the sparkline. |
| [Links](#links) | `url` | URL | Makes the card lead to a page. |

The shared [widget registration options](write-a-widget.md#place-and-load-a-widget) cover layout, loading and authorization.

## Overview content

### Cards

Give the stats in the order the user reads them. An overview spans the full grid by default:

```rust,standalone_crate {preview="Two stat cards, Warehouses showing 2 and Carrier showing Parcelway."}
# use app::*;
# use halogen::widgets::{Stat, StatsOverviewWidget};
# fn overview() -> StatsOverviewWidget {
StatsOverviewWidget::new([Stat::new("Warehouses", 2), Stat::new("Carrier", "Parcelway")])
# }
# fn main() {}
```

[Overview API](https://docs.rs/halogen/latest/halogen/widgets/struct.StatsOverviewWidget.html).

### Empty content

An overview without stats shows its `EmptyState`, or nothing when it has none. The empty state has a heading and an optional description, icon and link:

```rust,standalone_crate {title="src/admin/widgets/customer_spend.rs"}
# use app::*;
use halogen::widgets::{Context, EmptyState, Stat, StatsOverviewWidget, Widget};
use halogen::{Icon, ResourcePage};

use crate::admin::resources::OrderResource;
use crate::models::{Order, User};

/// What the customer whose page shows it has spent.
#[derive(Widget)]
pub struct CustomerSpend;

impl Widget for CustomerSpend {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let Some(key) = context.record_key() else {
            return Ok(StatsOverviewWidget::new([]));
        };
        let customer_id: i64 = key.parse()?;
        let orders = context
            .scope::<Order>(Order::query())
            .filter(Order::customer_id.eq(customer_id));
        if orders.clone().count().await? == 0 {
            return Ok(StatsOverviewWidget::new([]).empty_state(
                EmptyState::new("No orders yet")
                    .description("What the customer spends shows here.")
                    .icon(Icon::ShoppingCart)
                    .action("New order", OrderResource::url(ResourcePage::Create)?),
            ));
        }
        Ok(StatsOverviewWidget::new([
            Stat::count::<Order>().query(orders.clone()).label("Orders").await?,
            Stat::sum(Order::total).query(orders).label("Spent").await?.money("USD"),
        ]))
    }
}
# fn main() {}
```

An overview that holds a stat whose value is zero isn't empty. [Empty-state API](https://docs.rs/halogen/latest/halogen/widgets/struct.EmptyState.html).

## Values

### Supplied values

`Stat::new` shows a value that your code computes elsewhere, or text such as the carrier's name:

```rust,standalone_crate {preview="A stat card labelled Carrier that shows Parcelway."}
# use app::*;
# use halogen::widgets::Stat;
# fn stat() -> Stat {
Stat::new("Carrier", "Parcelway")
# }
# fn main() {}
```

[Stat constructor](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.new).

### Counts

A count starts from the model's type, whose plural model label is the stat's label unless you give another:

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
# use crate::models::{Customer, User};
# #[derive(Widget)]
# struct W;
# impl Widget for W {
#     type User = User;
#     type Filters = ();
#     type Content = StatsOverviewWidget;
#     async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
#         Ok(StatsOverviewWidget::new([
Stat::count::<Customer>()
    .query(context.scope::<Customer>(Customer::query()))
    .await?
#         ]))
#     }
# }
# fn main() {}
```

[Count API](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.count).

### Numeric aggregates

`sum`, `avg`, `min` and `max` take a typed numeric column. A sum of no records is zero, as Laravel's `sum` is, and any other aggregate of no records is a missing value:

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
# use crate::models::{Order, User};
# #[derive(Widget)]
# struct W;
# impl Widget for W {
#     type User = User;
#     type Filters = ();
#     type Content = StatsOverviewWidget;
#     async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
#         let orders = || context.scope::<Order>(Order::query());
#         Ok(StatsOverviewWidget::new([
Stat::avg(Order::total).query(orders()).label("Average order").await?.money("USD"),
Stat::max(Order::total).query(orders()).label("Largest order").await?.money("USD"),
#         ]))
#     }
# }
# fn main() {}
```

A sum, a minimum or a maximum keeps the column's kind of number. An integer travels as a JSON number up to 2^53 and as text past it, and a `Decimal` always travels as text, which the card formats as a number with every digit kept.

An average of an integer or a float column is a float, which the database computes. An average of a `Decimal` column, such as `Order::total`, is exact: one query reads the column's sum and its count of values, and Halogen divides them as decimals and rounds half-even to the sum's scale. On PostgreSQL, MySQL and MariaDB that scale is the column's, so the average of orders of `10.00`, `10.00` and `10.01` is `10.00`. SQLite stores a decimal as an integer or a float, so there the scale is the stored values' own. An amount past what a float holds, such as a total of more than 2^53 cents, keeps its last cent.

[Aggregate constructors](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.sum).

### Record scope

`query` takes the scoped query that the aggregate reads, before you await it. Without one, the aggregate reads the model's base query, which knows nothing of a resource's record scope:

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
# use crate::models::{Product, User};
# #[derive(Widget)]
# struct W;
# impl Widget for W {
#     type User = User;
#     type Filters = ();
#     type Content = StatsOverviewWidget;
#     async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
#         Ok(StatsOverviewWidget::new([
Stat::count::<Product>()
    .query(context.scope::<Product>(Product::query()).filter(Product::stock.eq(0)))
    .label("Out of stock")
    .await?
#         ]))
#     }
# }
# fn main() {}
```

[Query API](https://docs.rs/halogen/latest/halogen/widgets/struct.StatAggregate.html#method.query).

### Labels

`label` replaces the aggregate's label, the model's or the column's, before the query runs. Word it so that it names the period and the unit it measures.

[Label API](https://docs.rs/halogen/latest/halogen/widgets/struct.StatAggregate.html#method.label).

### Period comparisons

`compare_previous` compares the last number of days with the period of the same length before it, in two queries. Zero days count as one:

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
# use crate::models::{Customer, User};
# #[derive(Widget)]
# struct W;
# impl Widget for W {
#     type User = User;
#     type Filters = ();
#     type Content = StatsOverviewWidget;
#     async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
#         Ok(StatsOverviewWidget::new([
Stat::count::<Customer>()
    .query(context.scope::<Customer>(Customer::query()))
    .label("New customers")
    .compare_previous(Customer::created_at, 30)
    .await?
#         ]))
#     }
# }
# fn main() {}
```

A rise shows in the success color and a fall in the danger color. A previous value of zero, or none, leaves the comparison out. The direction alone doesn't say whether the result is good for the business, so word the label to make that plain.

[Comparison API](https://docs.rs/halogen/latest/halogen/widgets/struct.StatAggregate.html#method.compare_previous).

### Money

`money` takes a three-letter ISO 4217 currency code, which the builder uppercases. Any other shape panics as the stat is built:

```rust,standalone_crate {preview="A stat card labelled Shipping, this month that shows $1,250.50."}
# use app::*;
# use halogen::widgets::Stat;
# fn stat() -> Stat {
Stat::new("Shipping, this month", 1250.5).money("USD")
# }
# fn main() {}
```

[Money API](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.money).

### Locale

`locale` takes a BCP 47 tag such as `vi-VN`, on the `Stat` that an awaited aggregate gives. A tag of another shape, such as `vi_VN`, panics as the stat is built. The comparison keeps the page's locale.

[Locale API](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.locale).

## Appearance

### Icons

`icon` places an icon beside the label:

```rust,standalone_crate {preview="A stat card labelled Customers with a people icon, showing 60."}
# use app::*;
# use halogen::widgets::Stat;
# use halogen::Icon;
# fn stat() -> Stat {
Stat::new("Customers", 60).icon(Icon::Users)
# }
# fn main() {}
```

[Icon API](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.icon).

### Descriptions

`description` adds supporting text under the value, and `description_icon` draws an icon beside it when there is one:

```rust,standalone_crate {preview="A stat card labelled Returns showing 4, with Last 30 days under the figure."}
# use app::*;
# use halogen::widgets::Stat;
# fn stat() -> Stat {
Stat::new("Returns", 4).description("Last 30 days")
# }
# fn main() {}
```

[Description API](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.description).

### Sparklines

`chart` takes the points of a line in order, and a line needs at least two. A trend gives evenly spaced buckets:

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{Context, Interval, Stat, StatsOverviewWidget, Trend, Widget};
# use crate::models::{Order, User};
# #[derive(Widget)]
# struct W;
# impl Widget for W {
#     type User = User;
#     type Filters = ();
#     type Content = StatsOverviewWidget;
#     async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
let orders = context.scope::<Order>(Order::query());
let days = Trend::count(orders.clone(), Order::placed_at)
    .per(Interval::Day)
    .last(30)
    .await?;
let stat = Stat::count::<Order>()
    .query(orders)
    .await?
    .chart(days.iter().map(|day| day.aggregate));
#         Ok(StatsOverviewWidget::new([stat]))
#     }
# }
# fn main() {}
```

[Sparkline API](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.chart).

### Colors

`color` colors the description and the sparkline, and `description_color` and `chart_color` override each of those parts. A comparison's color keeps following its direction:

```rust,standalone_crate {preview="A stat card labelled Returns showing 4, with Up from 1 under the figure in red."}
# use app::*;
# use halogen::widgets::Stat;
# use halogen::Color;
# fn stat() -> Stat {
Stat::new("Returns", 4).description("Up from 1").color(Color::Danger)
# }
# fn main() {}
```

[Color API](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.color).

## Links

`url` makes the card lead to the records behind its figure:

```rust,standalone_crate {preview="A Pending stat card showing 12 and linking to the pending orders list."}
# use app::*;
use halogen::widgets::Stat;

fn stat() -> Stat {
    Stat::new("Pending", 12).url("/admin/orders?tab=pending")
}
# fn main() {}
```

`ListUrl<R>` builds the link to a resource's list from its resource type, rather than from a panel path written by hand:

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{ListUrl, Stat};
# use crate::admin::resources::{OrderResource, ProductResource};
# use crate::models::Product;
# fn stats() -> laravel::Result<[Stat; 2]> {
# Ok([
Stat::new("Pending", 12).url(ListUrl::<OrderResource>::new().tab("pending").url()?),
Stat::new("Archived", 3).url(
    ListUrl::<ProductResource>::new()
        .filter(Product::status, "archived")
        .url()?,
),
# ])
# }
# fn main() {}
```

`tab` selects a tab, `filter` takes a typed column and `filter_named` names any other filter. `url()` fails when the resource's panel isn't registered.

[List URL API](https://docs.rs/halogen/latest/halogen/widgets/struct.ListUrl.html).

## Testing

`widget_data::<W>().await` loads the widget's deferred content and returns its `schema::StatsOverview`. Assert its values as well as the [widget's visibility](../testing/pages-and-widgets.md):

```rust,no_run,test_harness {title="tests/dashboard.rs"}
use app::admin::widgets::ShopOverview;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_overview_opens_on_the_revenue(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let page = app.get("/admin").acting_as(&admin).await.assert_ok().assert_halogen();
    let overview = page.widget_data::<ShopOverview>().await;
    assert_eq!(overview.stats[0].label, "Revenue");
    Ok(())
}
```

## See also

- How-to: [Build a dashboard](dashboards.md)
- How-to: [Write a widget](write-a-widget.md)
- Reference: [Chart widgets](charts.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
