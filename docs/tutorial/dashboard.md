---
title: Build the shop's dashboard
description: Add 30-day statistics, a weekly revenue chart and an order-status chart to Shop's dashboard.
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

Fill the dashboard with the team's sales figures: revenue, orders, customer signups and average order value, followed by weekly revenue and order statuses. Each widget uses the resource's query scope for the signed-in user.

![Shop's dashboard with four statistics, daily sparklines, weekly revenue and orders by status](../../art/dashboard-light.webp)

## Before you start

Finish [Show an order](view-page.md), ending with order details and an items manager; keep the dashboard created in [Set up the shop](set-up.md).

## The dashboard shows 30-day statistics

Declare `pub mod widgets;` in `src/admin/mod.rs`. Write the overview widget:

```rust,standalone_crate {title="src/admin/widgets/shop_overview.rs"}
# use app::*;
use halogen::widgets::{
    Context, Interval, Stat, StatsOverviewWidget, Trend, TrendValue, Widget,
};
use halogen::{Color, Icon};

use crate::models::{Customer, Order, OrderStatus, User};

/// The last 30 days' revenue, orders, new customers and average order, each against the
/// 30 days before, with its day-by-day trend. Cancelled orders count for none of them.
#[derive(Widget)]
pub struct ShopOverview;

impl Widget for ShopOverview {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(
        context: &Context<'_, Self>,
    ) -> laravel::Result<StatsOverviewWidget> {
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

Declare `mod shop_overview;` and export `ShopOverview` in `src/admin/widgets/mod.rs`. Register it on the dashboard with `eager()` so its figures arrive with the page:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::admin::widgets::ShopOverview; // [!code ++]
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

Open `/admin`. Four cards show **Revenue**, **New orders**, **New customers** and **Average order**. Each compares the last 30 days with the preceding 30 days and draws a daily sparkline. The order queries exclude cancelled orders; customer signups use `Customer::created_at`.

## Revenue appears by week

Write the chart widget:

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

Declare `mod revenue_per_week;` and export `RevenuePerWeek` in the widgets module. Add it after the overview:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::admin::widgets::{RevenuePerWeek, ShopOverview};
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

Reload the dashboard and scroll to **Revenue per week**. The area chart loads when visible and shows 16 weekly buckets. Its vertical axis uses whole dollars; hover over a week to read its revenue. Cancelled orders contribute nothing to this chart.

## The dashboard groups recent orders by status

Write the status chart:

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

Declare `mod orders_by_status;` and export `OrdersByStatus` in the widgets module. Complete the dashboard registration:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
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
            .add::<OrdersByStatus>()
    }
}
# fn main() {}
```

Reload `/admin`. **Orders by status** shows a slice for each status among orders placed in the last 30 days. The charts sit side by side on a wide screen and stack on a narrow screen. Ship a recent open order from the list and return: its count moves to **Shipped**.

Log in as Sam. Both roles can list all of Shop's orders and customers, so they receive the same figures. Each chart loads its own data; an error appears in that widget's place while the other widgets remain visible.

## What you built

- A stats overview with 30-day comparisons and daily trends.
- An area chart of revenue across 16 weeks.
- A doughnut chart of recent orders by status.
- A dashboard with scoped queries and separate widget loading.

## Next

[Test the shop](tests.md)
