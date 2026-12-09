---
title: Stats widgets
description: A widget of figures side by side, each a count, sum, average, minimum or maximum of the user's records, with a sparkline and a comparison.
type: reference
related:
  - dashboards-and-widgets/write-a-widget
  - dashboards-and-widgets/charts
  - dashboards-and-widgets/dashboards
  - testing/pages-and-widgets
prerequisites:
  - dashboards-and-widgets
filament: StatsOverviewWidget
---

`StatsOverviewWidget` is a widget's content that lines figures up side by side, each a `Stat` with a label and a value.

## Usage

Shop's home page opens on four figures: the last 30 days' revenue, new orders, new customers and average order, each against the 30 days before, with its day-by-day trend. These are the first two of them:

```rust,standalone_crate {title="src/admin/widgets/shop_overview.rs"}
# use app::*;
use halogen::widgets::{Context, Interval, Stat, StatsOverviewWidget, Trend, Widget};
use halogen::{Color, Icon};

use crate::models::{Order, OrderStatus, User};

/// The last 30 days' revenue and orders, against the 30 days before.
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

A stat's value is a number, which the renderer writes in the panel's locale, or a text. `Stat::new` takes a value you worked out. `Stat::count`, `sum`, `avg`, `min` and `max` start an aggregate of a model's records, which `.await` runs and turns into a `Stat`. Options of the aggregate, `query`, `label` and `compare_previous`, come before the `.await`, and options of the figure's look come after it.

A stats overview spans every column of the dashboard's grid unless the widget's [`column_span`](write-a-widget.md#place-and-load-a-widget) says otherwise.

**Aggregates:** `sum`, `avg`, `min` and `max` take a column of an integer, a float or a `Decimal`, or an `Option` of one. A column of another type fails to compile. `compare_previous` takes a date or time column.

## Options

| Method | Takes | Does |
|---|---|---|
| [`StatsOverviewWidget::new`](#statsoverviewwidgetnew) | `IntoIterator<Item = Stat>` | The figures, in order |
| [`empty_state`](#empty_state) | `EmptyState` | Shows in the figures' place when there are none |
| [`Stat::new`](#statnew) | label, value | A figure you worked out |
| [`Stat::count`](#statcount) | the model | The number of a model's records |
| [`Stat::sum`](#statsum-avg-min-max), `avg`, `min`, `max` | a number column | An aggregate of a column |
| [`query`](#query) | the model's query | Aggregates these records rather than all |
| [`label`](#label) | `impl Into<String>` | The figure's label |
| [`compare_previous`](#compare_previous) | a date column, `u32` days | Shows the change against the days before |
| [`money`](#money) | `&str` currency | Writes the value as an amount of money |
| [`icon`](#icon) | `Icon` | An icon beside the label |
| [`description`](#description), [`description_icon`](#description_icon) | text, `Icon` | A line under the value |
| [`chart`](#chart) | `IntoIterator<Item = f64>` | A sparkline under the value |
| [`color`](#color), [`description_color`](#description_color), [`chart_color`](#chart_color) | `Color` | Colors the description and the sparkline |
| [`url`](#url) | `impl Into<String>` | Makes the figure a link |

The widget's own options, such as who sees it and when it loads, are in [Write a widget](write-a-widget.md#place-and-load-a-widget).

## The overview

### `StatsOverviewWidget::new`

The overview of the stats, in the order they show.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{Stat, StatsOverviewWidget};
# fn overview() -> StatsOverviewWidget {
StatsOverviewWidget::new([Stat::new("Warehouses", 2), Stat::new("Carrier", "Parcelway")])
# }
# fn main() {}
```

[`StatsOverviewWidget` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.StatsOverviewWidget.html)

### `empty_state`

What shows in the stats' place when the overview has none: a heading, and optionally a `description`, an `icon` and an `action` that links to the page the data comes from. Without an empty state, an overview with no stats shows nothing.

This widget, at the foot of a customer's edit page, shows what the customer spent, or, before their first order, a link to place one:

```rust,standalone_crate {title="src/admin/widgets/customer_spend.rs"}
# use app::*;
use halogen::widgets::{Context, EmptyState, Stat, StatsOverviewWidget, Widget};
use halogen::{Icon, ResourcePage};

use crate::admin::resources::OrderResource;
use crate::models::{Order, User};

/// What the customer whose page shows it has spent.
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

[`EmptyState` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.EmptyState.html)

## Values

### `Stat::new`

A figure whose value you worked out: a number or a text.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::Stat;
# fn stat() -> Stat {
Stat::new("Carrier", "Parcelway")
# }
# fn main() {}
```

[`Stat::new` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.new)

### `Stat::count`

The number of the model's records, labelled with the model's plural name, as its resource's navigation item is: "Customers" for `Customer`.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
# use crate::models::{Customer, User};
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

[`Stat::count` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.count)

### `Stat::sum`, `avg`, `min`, `max` [#statsum-avg-min-max]

An aggregate of a number column over the model's records, labelled with the column's name. A sum of no records is `0`.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
# use crate::models::{Order, User};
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

[`Stat::sum` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.sum)

### `query`

Aggregates the records of a query rather than all of the model's. Pass a query from [`context.scope`](write-a-widget.md#compute-what-it-shows), so the figure counts only what the user may list, and only the current tenant's records in a panel with tenants.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
# use crate::models::{Product, User};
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

[`query` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.StatAggregate.html#method.query)

### `label`

The figure's label, in place of the model's plural name or the column's name.

[`label` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.StatAggregate.html#method.label)

### `compare_previous`

Aggregates the records dated by a column within the last given number of days, does the same for as many days before them, and shows the change under the value, as "+12% vs the previous 30 days". A rise shows in the success color and a fall in the danger color. With nothing to compare against, such as no records in the earlier days, the stat shows no change. A count of `0` days counts as 1.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
# use crate::models::{Customer, User};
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

Two queries run, one for each span of days.

[`compare_previous` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.StatAggregate.html#method.compare_previous)

### `money`

Writes the value as an amount in a currency, an ISO 4217 code, in the panel's locale, as "$1,250.50". A code that isn't three ASCII letters panics with ``the currency of the `Revenue` stat is an ISO 4217 code, such as "EUR", not "US"``, for `money("US")`.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::Stat;
# fn stat() -> Stat {
Stat::new("Shipping, this month", 1250.5).money("USD")
# }
# fn main() {}
```

[`money` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.money)

## Look

### `icon`

An icon beside the label.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::Stat;
# use halogen::Icon;
# fn stat() -> Stat {
Stat::new("Customers", 60).icon(Icon::Users)
# }
# fn main() {}
```

[`icon` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.icon)

### `description`

A line of text under the value.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::Stat;
# fn stat() -> Stat {
Stat::new("Returns", 4).description("Last 30 days")
# }
# fn main() {}
```

[`description` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.description)

### `description_icon`

An icon beside the description, such as `Icon::TrendingUp`.

[`description_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.description_icon)

### `chart`

A sparkline of values under the figure, such as a [`Trend`](charts.md#trends)'s values for each day.

```rust,standalone_crate
# use app::*;
# use halogen::widgets::{Context, Interval, Stat, StatsOverviewWidget, Trend, Widget};
# use crate::models::{Order, User};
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

[`chart` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.chart)

### `color`

Colors the description and the sparkline, in one of the panel's [colors](../panels/colors.md).

```rust,standalone_crate
# use app::*;
# use halogen::widgets::Stat;
# use halogen::Color;
# fn stat() -> Stat {
Stat::new("Returns", 4).description("Up from 1").color(Color::Danger)
# }
# fn main() {}
```

[`color` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.color)

### `description_color`

Colors the description and its icon alone, over `color`.

[`description_color` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.description_color)

### `chart_color`

Colors the sparkline alone, over `color`. Shop gives each of its four figures its own.

[`chart_color` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.chart_color)

## Links

### `url`

Makes the whole figure a link, such as to the records it counts. `ListUrl` builds the URL of a resource's list, typed by the resource, opening on a tab and with filters set:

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

`ListUrl` takes these methods:

- `tab(name)` opens the list's tab of that name.
- `filter(column, value)` sets the list's filter on a column of the resource's model.
- `filter_named(name, value)` sets a filter named apart from a column, such as a query filter.
- `url()` gives the absolute URL, and fails when no panel of the resource's users is registered.

[`ListUrl` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ListUrl.html)

## Testing

`widget_data::<W>()` on a page reads what the page received of a widget, typed: a `schema::StatsOverview` for a stats overview. It reloads the widget's data for a widget that isn't eager. [Test pages, dashboards and widgets](../testing/pages-and-widgets.md) covers the rest.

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

- Guide: [Write a widget](write-a-widget.md)
- Reference: [Chart widgets](charts.md)
- Guide: [Build a dashboard](dashboards.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
