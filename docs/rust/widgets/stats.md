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

Build aggregates in the widget's content function, using scoped queries:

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

Configure the aggregate before awaiting it. The result is a `Stat` whose methods configure presentation. Numbers follow the page locale; supplied text stays text. Missing values show an em dash.

**Binds to:** model queries for counts and aggregates; supplied JSON-compatible values for `Stat::new`.

**Compiles only on:** numeric columns, including optional numeric columns, for sums, averages, minima and maxima. Period comparisons require a date or timestamp column.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Cards](#cards) | `StatsOverviewWidget::new` | iterable of `Stat` | Sets card order. |
| [Empty content](#empty-content) | `empty_state` | `EmptyState` | Replaces an empty overview. |
| [Supplied values](#supplied-values) | `Stat::new` | label, value | Displays application data. |
| [Counts](#counts) | `Stat::count` | model type | Counts records. |
| [Numeric aggregates](#numeric-aggregates) | `sum`, `avg`, `min`, `max` | numeric column | Computes a value. |
| [Record scope](#record-scope) | `query` | model query | Chooses aggregate records. |
| [Labels](#labels) | `label` | text | Replaces the aggregate label. |
| [Period comparisons](#period-comparisons) | `compare_previous` | date column, days | Compares consecutive periods. |
| [Money](#money) | `money` | currency code | Formats an amount. |
| [Locale](#locale) | `locale` | language tag | Overrides value formatting. |
| [Icons](#icons) | `icon` | `Icon` | Adds a label icon. |
| [Descriptions](#descriptions) | `description`, `description_icon` | text; `Icon` | Adds supporting text and its icon. |
| [Sparklines](#sparklines) | `chart` | iterable of `f64` | Plots a sequence. |
| [Colors](#colors) | `color`, `description_color`, `chart_color` | `Color` | Colors descriptions and sparklines. |
| [Links](#links) | `url` | URL | Makes a card navigable. |

Use the shared [widget registration options](write-a-widget.md#place-and-load-a-widget) for layout, loading and authorization.

## Overview content

### Cards

Supply stats in the order the user should read them. Overviews span the full grid by default:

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

An overview with no stats displays its `EmptyState`, or nothing without one. The empty state has a heading and optional description, icon and link action:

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

An overview containing a zero-valued stat isn't empty. [Empty-state API](https://docs.rs/halogen/latest/halogen/widgets/struct.EmptyState.html).

## Values

### Supplied values

Use `Stat::new` for values computed elsewhere or text such as the carrier name:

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

Start a count with the model type. Its plural model name supplies the default label:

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

Choose `sum`, `avg`, `min` or `max` over a typed numeric column. Empty sums yield zero; other empty aggregates yield a missing value:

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

[Aggregate constructors](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.sum).

### Record scope

Pass a scoped query before awaiting the aggregate. Omitting it uses the model's base query, which doesn't inherit resource access boundaries:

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

`label` replaces the aggregate's default model or column label before the query runs. Choose wording that identifies the measured period and unit.

[Label API](https://docs.rs/halogen/latest/halogen/widgets/struct.StatAggregate.html#method.label).

### Period comparisons

`compare_previous` compares the last number of days with the equally long preceding period. Zero days means one. It runs two queries:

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

A rise uses success color and a fall danger color. Earlier zero or missing values suppress the comparison. Direction alone doesn't determine whether a business result is desirable; word the label accordingly.

[Comparison API](https://docs.rs/halogen/latest/halogen/widgets/struct.StatAggregate.html#method.compare_previous).

### Money

Use a three-letter ISO 4217 currency code. The builder uppercases it and panics on other shapes:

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

`locale` takes a BCP 47 tag such as `vi-VN` after awaiting an aggregate. Invalid tags such as `vi_VN` panic while building the stat. Comparison formatting still follows the page locale.

[Locale API](https://docs.rs/halogen/latest/halogen/widgets/struct.Stat.html#method.locale).

## Appearance

### Icons

Place an icon beside the label:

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

Add supporting text with `description`. `description_icon` draws an icon beside that text when it exists:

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

Pass ordered points to `chart`. A line needs at least two points. A trend supplies evenly spaced buckets:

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

`color` colors the description and sparkline. `description_color` and `chart_color` override those parts independently; comparison colors continue to follow direction:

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

Make the card lead to the records behind the figure:

```rust,standalone_crate {preview="A Pending stat card showing 12 and linking to the pending orders list."}
# use app::*;
use halogen::widgets::Stat;

fn stat() -> Stat {
    Stat::new("Pending", 12).url("/admin/orders?tab=pending")
}
# fn main() {}
```

Build application links through `ListUrl<R>` rather than hard-coding panel paths:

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

`tab` selects a tab, `filter` takes a typed column, and `filter_named` addresses another filter. `url()` fails when the resource's panel isn't registered.

[List URL API](https://docs.rs/halogen/latest/halogen/widgets/struct.ListUrl.html).

## Testing

`widget_data::<W>().await` loads deferred content and returns `schema::StatsOverview`. Assert data as well as [widget visibility](../testing/pages-and-widgets.md):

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
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
