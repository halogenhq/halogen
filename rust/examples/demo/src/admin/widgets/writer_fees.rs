use halogen::Color;
use halogen::i18n::timezone;
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
use laravel::lang;

use crate::admin::dashboard::{DashboardFilters, start_of_day};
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
        let today = laravel::now().with_time_zone(timezone()).date();
        let month = start_of_day(today.first_of_month())?;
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
