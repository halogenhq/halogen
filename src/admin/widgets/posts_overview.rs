use halogen::widgets::{Context, Interval, Stat, StatsOverviewWidget, Trend, Widget};
use halogen::{Color, Icon};

use crate::admin::dashboard::DashboardFilters;
use crate::models::{Post, User};

/// The posts that the user may list, of the filters' status: how many, how many are published, and
/// how long they take to read.
pub struct PostsOverview;

impl Widget for PostsOverview {
    type User = User;
    type Filters = DashboardFilters;
    type Content = StatsOverviewWidget;

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let posts = || {
            let posts = context.scope::<Post>(Post::query());
            match &context.filters().status {
                Some(status) => posts.filter(Post::status.eq(status.clone())),
                None => posts,
            }
        };
        let weekly = Trend::count(posts(), Post::created_at)
            .per(Interval::Day)
            .last(7)
            .await?;
        Ok(StatsOverviewWidget::new([
            Stat::count::<Post>()
                .query(posts())
                .await?
                .description("New posts this week")
                .description_icon(Icon::TrendingUp)
                .color(Color::Success)
                .chart(weekly.iter().map(|day| day.aggregate)),
            Stat::count::<Post>()
                .query(posts().filter(Post::published.eq(true)))
                .label("Published")
                .await?,
            Stat::avg(Post::reading_time)
                .query(posts())
                .label("Average reading time (min)")
                .await?,
        ]))
    }
}
