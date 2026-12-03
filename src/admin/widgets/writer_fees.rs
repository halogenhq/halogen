use halogen::Color;
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
use laravel::time::today;

use crate::admin::dashboard::DashboardFilters;
use crate::models::{Post, User};

/// What the magazine owes its freelance writers for the posts published this month, which only
/// admins see.
pub struct WriterFees;

impl Widget for WriterFees {
    type User = User;
    type Filters = DashboardFilters;
    type Content = StatsOverviewWidget;

    const HEADING: Option<&'static str> = Some("Writer fees this month");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let month = today().first_of_month().at(0, 0, 0, 0).in_tz("UTC")?.timestamp();
        Ok(StatsOverviewWidget::new([Stat::sum(Post::fee)
            .query(Post::query().filter(Post::published_at.ge(month)))
            .label("Fees (VND)")
            .await?
            .color(Color::Warning)]))
    }
}
