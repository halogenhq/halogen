//#region getting-started/tutorial-actions/dashboard-1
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

        let revenue = Trend::of(paid(), Order::placed_at)
            .per(Interval::Day)
            .last(30)
            .sum(Order::total)
            .await?;
        let orders = Trend::of(paid(), Order::placed_at)
            .per(Interval::Day)
            .last(30)
            .count()
            .await?;
        let signups = Trend::of(customers(), Customer::created_at)
            .per(Interval::Day)
            .last(30)
            .count()
            .await?;
        let average = Trend::of(paid(), Order::placed_at)
            .per(Interval::Day)
            .last(30)
            .avg(Order::total)
            .await?;

        Ok(StatsOverviewWidget::new([
            Stat::of(paid())
                .label("Revenue")
                .compare_previous(Order::placed_at, 30)
                .sum(Order::total)
                .await?
                .money("USD")
                .icon(Icon::DollarSign)
                .chart_color(Color::Success)
                .chart(daily(&revenue)),
            Stat::of(paid())
                .label("New orders")
                .compare_previous(Order::placed_at, 30)
                .count()
                .await?
                .icon(Icon::ShoppingCart)
                .chart_color(Color::Primary)
                .chart(daily(&orders)),
            Stat::of(customers())
                .label("New customers")
                .compare_previous(Customer::created_at, 30)
                .count()
                .await?
                .icon(Icon::UserPlus)
                .chart_color(Color::Info)
                .chart(daily(&signups)),
            Stat::of(paid())
                .label("Average order")
                .compare_previous(Order::placed_at, 30)
                .avg(Order::total)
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
//#endregion getting-started/tutorial-actions/dashboard-1
