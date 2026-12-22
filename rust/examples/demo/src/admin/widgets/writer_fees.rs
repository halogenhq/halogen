use halogen::Color;
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
use laravel::lang;
use laravel::time::today;

use crate::admin::dashboard::DashboardFilters;
use crate::models::{Post, User};

/// What the title owes its writers for the posts published this month, which only admins see:
/// the dashboard computes it for no one else.
#[derive(Widget)]
pub struct WriterFees;

impl Widget for WriterFees {
    type User = User;
    type Filters = DashboardFilters;
    type Content = StatsOverviewWidget;

    fn heading(_context: &Context<'_, Self>) -> Option<String> {
        Some(lang::get!("Writer fees this month"))
    }

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let month = today().first_of_month().at(0, 0, 0, 0).in_tz("UTC")?.timestamp();
        let published = || {
            context
                .scope::<Post>(Post::query())
                .filter(Post::published.eq(true))
                .filter(Post::published_at.ge(month))
        };
        Ok(StatsOverviewWidget::new([
            Stat::of(published())
                .label("Fees")
                .sum(Post::fee)
                .await?
                .money("VND")
                .color(Color::Warning),
            Stat::of(published())
                .label("Highest fee")
                .max(Post::fee)
                .await?
                .money("VND"),
        ]))
    }
}
