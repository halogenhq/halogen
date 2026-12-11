---
title: Build the shop's dashboard
description: Summarize scoped sales with comparison statistics, daily trends, weekly revenue and recent orders by status.
type: tutorial
related:
  - widgets/dashboards
  - widgets/stats
  - widgets/charts
  - testing/pages-and-widgets
prerequisites:
  - tutorial/view-page
---

Fill the home page with sales statistics and charts. The dashboard compares recent revenue, order counts and customer signups, then displays weekly revenue and orders by status.

![Shop's dashboard with four statistics, daily sparklines and two charts.](../../../art/dashboard-light.webp)

## Before you start

Finish [Show an order](view-page.md). Keep the empty ShopDashboard created during setup and the seeded sales records.

## The overview compares two periods

Declare `pub mod widgets;` in the admin module. Write and export the overview widget:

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


Declare `mod shop_overview;` and `pub use shop_overview::ShopOverview;` in `src/admin/widgets/mod.rs`. Register the overview on the dashboard:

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


Open `/admin`. Revenue, order count, signup count and average order compare the last 30 days with the preceding period. Sparklines use daily buckets. Order queries exclude Cancelled; signup queries count customers independently.

The overview arrives eagerly with the page. Its queries use the widget context's resource scope, which matters when a later application restricts users or tenants.

## Revenue appears in weekly buckets

Write and export the revenue chart:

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


Add `mod revenue_per_week;` and its public export. Replace the dashboard declaration with this complete registration:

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


Scroll to **Revenue per week**. The area chart loads when visible and displays 16 weekly buckets with a USD axis. Cancelled orders contribute no revenue. The [charts reference](../widgets/charts.md) describes dataset and axis options.

## Recent orders appear by status

Write and export the status chart:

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


Declare `mod orders_by_status;` and its public export, then complete the dashboard:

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


Reload `/admin`. **Orders by status** groups orders placed in the last 30 days. Ship a recent open order and revisit the dashboard to check that its status count moves.

Both roles see the same figures because their resource scopes admit the same orders and customers. The chart's data request is separate from the overview; a widget failure is presented at that widget rather than requiring an unrelated chart to fail too.

Keep aggregate query cost in mind as store history grows. Deferred rendering changes when work runs, while indexes and query design determine its database cost. [Performance](../concepts/performance.md) explains that distinction.

## What you built

- A scoped overview with 30-day comparisons.
- Daily trend sparklines for the overview.
- A 16-week revenue chart.
- Recent orders grouped by status with independent widget loading.

## Next

[Test the shop](tests.md)
