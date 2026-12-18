use halogen::Color;
use halogen::i18n::Catalog;
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
use laravel::time::today;

use crate::admin::dashboard::DashboardFilters;
use crate::admin::newsroom::Newsroom;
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
        Some(Newsroom::WriterFees.message())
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
                .label(Newsroom::Fees)
                .sum(Post::fee)
                .await?
                .money("VND")
                .color(Color::Warning),
            Stat::of(published())
                .label(Newsroom::HighestFee)
                .max(Post::fee)
                .await?
                .money("VND"),
        ]))
    }
}
