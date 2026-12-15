use app::*;
//#region upgrade/0-4/aggregates-before
use halogen::widgets::{Context, Interval, Stat, StatsOverviewWidget, Trend, Widget};

use crate::models::{Order, OrderStatus, User};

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
                .chart(revenue.iter().map(|day| day.aggregate)),
            Stat::count::<Order>().query(paid()).label("Orders").await?,
        ]))
    }
}
//#endregion upgrade/0-4/aggregates-before

fn main() {}
