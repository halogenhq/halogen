---
title: Build the shop's dashboard
description: Fill Shop's home page with the last 30 days' revenue, orders and customers against the 30 before, a chart of revenue per week and the orders by status.
type: tutorial
related:
  - dashboards-and-widgets/dashboards
  - dashboards-and-widgets/stats
  - dashboards-and-widgets/charts
  - dashboards-and-widgets/write-a-widget
  - tutorial/tests
prerequisites:
  - tutorial/view-page
  - dashboards-and-widgets/index
---

This chapter fills the empty home page that [Set up the shop](set-up.md) left. Three widgets tell the team how the month went: four figures with their daily trends, each against the 30 days before; a chart of revenue for each of the last 16 weeks; and a doughnut of the month's orders by status. Each widget counts only the orders and customers its user may see.

![Shop's dashboard: Revenue, New orders, New customers and Average order with their changes and sparklines, an area chart of revenue per week, and a doughnut of the orders by status](../../art/dashboard-light.webp)

## Before you start

You finished [Show an order](view-page.md): orders have a View page with their items.

## The month's figures open the dashboard

A widget is a type that implements `Widget`. Its `Content` says what kind of widget it is, and its `content` function builds that from a `Context`, which knows the user. The first is a stats overview of four figures. Create a module for the panel's widgets, declared with `pub mod widgets;` in `src/admin/mod.rs`, and write it:

```rust,standalone_crate {title="src/admin/widgets/shop_overview.rs"}
# use app::*;
use halogen::widgets::{Context, Interval, Stat, StatsOverviewWidget, Trend, TrendValue, Widget};
use halogen::{Color, Icon};

use crate::models::{Customer, Order, OrderStatus, User};

/// The last 30 days' revenue, orders, new customers and average order, each against the 30 days
/// before, with its day-by-day trend. Cancelled orders count for none of them.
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
        let customers = || context.scope::<Customer>(Customer::query());

        let revenue = Trend::sum(paid(), Order::placed_at, Order::total)
            .per(Interval::Day)
            .last(30)
            .await?;
        let orders = Trend::count(paid(), Order::placed_at)
            .per(Interval::Day)
            .last(30)
            .await?;
        let signups = Trend::count(customers(), Customer::created_at)
            .per(Interval::Day)
            .last(30)
            .await?;
        let average = Trend::avg(paid(), Order::placed_at, Order::total)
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
                .chart(daily(&revenue)),
            Stat::count::<Order>()
                .query(paid())
                .label("New orders")
                .compare_previous(Order::placed_at, 30)
                .await?
                .icon(Icon::ShoppingCart)
                .chart_color(Color::Primary)
                .chart(daily(&orders)),
            Stat::count::<Customer>()
                .query(customers())
                .label("New customers")
                .compare_previous(Customer::created_at, 30)
                .await?
                .icon(Icon::UserPlus)
                .chart_color(Color::Info)
                .chart(daily(&signups)),
            Stat::avg(Order::total)
                .query(paid())
                .label("Average order")
                .compare_previous(Order::placed_at, 30)
                .await?
                .money("USD")
                .icon(Icon::Receipt)
                .chart_color(Color::Warning)
                .chart(daily(&average)),
        ]))
    }
}

fn daily(trend: &[TrendValue]) -> impl Iterator<Item = f64> {
    trend.iter().map(|day| day.aggregate)
}
# fn main() {}
```

- `context.scope::<Order>(Order::query())` narrows the query to the orders that the orders' resource lets this user list, as the list does. Shop's team sees every order, but the widget follows any scope the resource gains later.
- `Trend::sum`, `count` and `avg` group the records by day over the last 30 days, in one query each, with a value for every day: `0` for a day without orders, so the sparkline's days stay evenly spaced.
- `compare_previous(Order::placed_at, 30)` aggregates the last 30 days and the 30 before them, and shows the change under the figure, as "+12% vs the previous 30 days".
- `chart` draws the trend as a sparkline in the card.

Export the widget from `src/admin/widgets/mod.rs` with `mod shop_overview;` and `pub use shop_overview::ShopOverview;`, then add it to the dashboard. The team looks at these figures first, so they come with the page rather than right after it:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
# use app::admin::widgets::ShopOverview;
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::models::User;

/// The panel's home page: how the shop did over the last month.
pub struct ShopDashboard;

impl PanelPage for ShopDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for ShopDashboard {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<ShopOverview>(|widget| widget.eager()) // [!code ++]
    }
}
# fn main() {}
```

The dashboard file imports the widget, as `use crate::admin::widgets::ShopOverview;`. Open `/admin`. Four cards fill the top of the dashboard: Revenue and Average order in dollars, New orders and New customers as counts. Each shows its change against the 30 days before in green or red, and a sparkline of its days.

## A chart shows the revenue per week

A chart widget returns a `ChartWidget`. Here it's an area chart of the revenue of each of the last 16 weeks:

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
    const DESCRIPTION: Option<&'static str> = Some("The last 16 weeks, cancelled orders excluded.");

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

`trend` turns the weeks into the chart's labels and its one dataset. The y axis writes its values as whole dollars. Export it beside the first widget and add it to the dashboard:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
# use app::admin::widgets::{RevenuePerWeek, ShopOverview};
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::models::User;

/// The panel's home page: how the shop did over the last month.
pub struct ShopDashboard;

impl PanelPage for ShopDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for ShopDashboard {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
            .add_with::<ShopOverview>(|widget| widget.eager())
            .add::<RevenuePerWeek>() // [!code ++]
    }
}
# fn main() {}
```

Reload the dashboard. Under the figures, **Revenue per week** draws its 16 weeks, with the description under its heading. A chart loads its data once it scrolls into view, so a dashboard with many charts sends only what the screen shows. Hover a week to read its revenue.

## The orders by status close the dashboard

The last widget counts the last 30 days' orders of each status, and draws them as a doughnut with a slice per status:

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

`OrderStatus::VALUES`, which `halogen::HasOptions` gives the enum, lists the statuses in their order, and `HasLabel::label` names each slice as the badges do. Export it and add it last:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
# use app::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::models::User;

/// The panel's home page: how the shop did over the last month.
pub struct ShopDashboard;

impl PanelPage for ShopDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for ShopDashboard {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
            .add_with::<ShopOverview>(|widget| widget.eager())
            .add::<RevenuePerWeek>()
            .add::<OrdersByStatus>() // [!code ++]
    }
}
# fn main() {}
```

Reload the dashboard. **Orders by status** sits beside the revenue chart on a wide screen, and under it on a narrow one: a chart covers one column of the dashboard's grid, and the stats overview covers them all. Ship an order from the list and come back: the Shipped slice grows by one.

Each widget's data reaches the page as a prop of its own, which the page asks for right after it renders, so a slow widget holds no other up, and one that fails shows its error in its own place. Log in as Sam, and the dashboard reads the same, since the orders' and customers' resources let the staff list every record.

## What you built

- `ShopOverview`, four figures with their changes and daily sparklines, sent with the page.
- `RevenuePerWeek`, an area chart of the last 16 weeks' revenue.
- `OrdersByStatus`, a doughnut of the month's orders by status.
- A dashboard that lists them, each counting only what its user may see.

## Next

[Test the shop](tests.md) checks all of this on every `cargo test`.
