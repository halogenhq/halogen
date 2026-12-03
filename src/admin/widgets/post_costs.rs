use halogen::Color;
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};

use crate::admin::dashboard::DashboardFilters;
use crate::models::{Post, User};

/// What the posts cost to write, which only admins see: the dashboard shows it to those that
/// `PostPolicy::view_cost` allows, and computes it for no one else.
pub struct PostCosts;

impl Widget for PostCosts {
    type User = User;
    type Filters = DashboardFilters;
    type Content = StatsOverviewWidget;

    const HEADING: Option<&'static str> = Some("Costs");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let posts = || context.scope::<Post>(Post::query());
        Ok(StatsOverviewWidget::new([
            Stat::sum(Post::cost)
                .query(posts())
                .label("Total cost (USD)")
                .await?
                .color(Color::Warning),
            Stat::max(Post::cost)
                .query(posts())
                .label("Most expensive post (USD)")
                .await?,
        ]))
    }
}
