---
title: Stats widgets
description: Display labelled figures with aggregates, period comparisons, sparklines and links to their records.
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

`StatsOverviewWidget` displays labelled figures as a row of cards, with optional comparisons, descriptions, links and sparklines.

## Usage

Shop's overview compares revenue, orders, customer signups and average order value across two 30-day periods. This example defines its revenue and order cards:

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

Set aggregate options before `.await`; it runs the query and returns a `Stat`. Set display options on the returned stat. Direct values use `Stat::new`. Numbers use the page's formatting locale, and plain text displays as supplied. Missing values display an em dash.

The overview spans the dashboard's full grid unless its registration sets [`column_span`](write-a-widget.md#place-and-load-a-widget).

**Compiles only on:** `sum`, `avg`, `min` and `max` accept integer, floating-point or `Decimal` columns, including optional columns. `compare_previous` requires a date or time column.

## Options

| Method | Takes | Does |
|---|---|---|
| [`StatsOverviewWidget::new`](#statsoverviewwidgetnew) | `IntoIterator<Item = Stat>` | Sets the cards in display order. |
| [`empty_state`](#empty_state) | `EmptyState` | Replaces an overview without stats. |
| [`Stat::new`](#statnew) | label, value | Creates a stat from a supplied value. |
| [`Stat::count`](#statcount) | model type | Starts a record count. |
| [`Stat::sum`, `avg`, `min`, `max`](#statsum-avg-min-max) | numeric column | Starts an aggregate. |
| [`query`](#query) | model query | Sets the records to aggregate. |
| [`label`](#label) | `impl Into<String>` | Sets the aggregate's label. |
| [`compare_previous`](#compare_previous) | date column, `u32` days | Compares consecutive periods. |
| [`money`](#money) | `&str` currency | Formats a monetary value. |
| [`locale`](#locale) | `&str` language tag | Overrides the value's formatting locale. |
| [`icon`](#icon) | `Icon` | Places an icon beside the label. |
| [`description`](#description) | `impl Into<String>` | Adds text below the value. |
| [`description_icon`](#description_icon) | `Icon` | Adds an icon to the description. |
| [`chart`](#chart) | `IntoIterator<Item = f64>` | Supplies sparkline points. |
| [`color`](#color) | `Color` | Colors the description and sparkline. |
| [`description_color`](#description_color) | `Color` | Overrides the description color. |
| [`chart_color`](#chart_color) | `Color` | Overrides the sparkline color. |
| [`url`](#url) | `impl Into<String>` | Links the card to a page. |

Shared widget options are in [Write a widget](write-a-widget.md#place-and-load-a-widget).

## The overview

### `StatsOverviewWidget::new`

Pass the stats in the order readers should see them. Each becomes a separate card.

```rust,standalone_crate {preview="Two stat cards, Warehouses showing 2 and Carrier showing Parcelway."}
# use app::*;
# use halogen::widgets::{Stat, StatsOverviewWidget};
# fn overview() -> StatsOverviewWidget {
StatsOverviewWidget::new([Stat::new("Warehouses", 2), Stat::new("Carrier", "Parcelway")])
# }
# fn main() {}
```

[`StatsOverviewWidget` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.StatsOverviewWidget.html)

### `empty_state`

An empty overview displays its `EmptyState`, or nothing if none is supplied. The empty state takes a heading and optional `description`, `icon` and link `action`. This customer-page widget offers a link to place an order when the customer has none:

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

Supply a label and a value computed by your application. The value can be a number or text.

```rust,standalone_crate {preview="A stat card labelled Carrier that shows Parcelway."}
# use app::*;
# use halogen::widgets::Stat;
# fn stat() -> Stat {
Stat::new("Carrier", "Parcelway")
# }
# fn main() {}
```

[`Stat::new` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.new)

### `Stat::count`

Count records of the model. The default label is its plural model name, such as “Customers”.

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

Aggregate a numeric column. The default label comes from the column name. An empty sum returns `0`; an empty average, minimum or maximum returns a missing value.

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

Pass the records to aggregate. Use [`context.scope`](write-a-widget.md#compute-what-it-shows) to apply the resource's user and tenant scope before adding further conditions. Without `query`, the aggregate uses the model's base query.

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

Replace the aggregate's default model or column label before awaiting it.

[`label` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.StatAggregate.html#method.label)

### `compare_previous`

Compare the aggregate over the last `days` with the equally long period immediately before it. The date column determines which records belong to each period; `0` days is treated as one day. Two queries run.

The card shows the percentage change below its value, with success color for a rise and danger color for a fall. A zero or missing earlier value produces no comparison.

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

[`compare_previous` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.StatAggregate.html#method.compare_previous)

### `money`

Format the value with an ISO 4217 currency code, such as `"USD"`. Halogen uppercases the code and requires three ASCII letters; an invalid code panics when the stat is built.

```rust,standalone_crate {preview="A stat card labelled Shipping, this month that shows $1,250.50."}
# use app::*;
# use halogen::widgets::Stat;
# fn stat() -> Stat {
Stat::new("Shipping, this month", 1250.5).money("USD")
# }
# fn main() {}
```

[`money` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.money)

### `locale`

Format the stat's value using a BCP 47 language tag such as `"vi-VN"`, overriding the page's formatting locale. Call it on the `Stat`, after awaiting an aggregate. An invalid tag, such as `"vi_VN"`, panics when the stat is built. The comparison keeps the page's formatting locale.

[`locale` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.locale)

## Look

### `icon`

Place an icon beside the label.

```rust,standalone_crate {preview="A stat card labelled Customers with a people icon, showing 60."}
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

Add supporting text below the value and comparison.

```rust,standalone_crate {preview="A stat card labelled Returns showing 4, with Last 30 days under the figure."}
# use app::*;
# use halogen::widgets::Stat;
# fn stat() -> Stat {
Stat::new("Returns", 4).description("Last 30 days")
# }
# fn main() {}
```

[`description` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.description)

### `description_icon`

Place an icon beside the description. It displays when the stat has description text.

[`description_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.description_icon)

### `chart`

Supply a sparkline's values in sequence. The renderer draws a line when there are at least two points. A [trend](charts.md#trends) supplies time-bucketed values:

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

Set the description and sparkline to one of the panel's [colors](../panels/colors.md). Comparison colors follow the direction of change independently.

```rust,standalone_crate {preview="A stat card labelled Returns showing 4, with Up from 1 under the figure in red."}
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

Override the description text and icon color without changing the sparkline.

[`description_color` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.description_color)

### `chart_color`

Override the sparkline color without changing the description.

[`chart_color` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.chart_color)

## Links

### `url`

Make the entire card a link. Use `ListUrl<R>` for a typed resource-list URL with a selected tab or filter:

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

`ListUrl::tab(name)` selects a tab. `filter(column, value)` sets a model-column filter; `filter_named(name, value)` sets a named filter. `url()` returns the absolute list URL and fails if no panel for the resource's users is registered.

[`ListUrl` on docs.rs](https://docs.rs/halogen/latest/halogen/widgets/struct.ListUrl.html)

## Testing

Read a stats overview with `widget_data::<W>().await`, which returns `schema::StatsOverview`. It fetches deferred content when needed. [Test pages, dashboards and widgets](../testing/pages-and-widgets.md) covers visibility and data assertions.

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
