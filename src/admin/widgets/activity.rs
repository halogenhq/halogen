use halogen::widgets::{ChartWidget, Context, Dataset, Interval, Trend, Widget};
use laravel::time::{ToSpan, today};

use crate::admin::dashboard::DashboardFilters;
use crate::models::{Comment, Post, User};

/// The posts and comments written each day, from the filters' first day, or else over the last 30
/// days, of those that the user may list.
pub struct Activity;

impl Widget for Activity {
    type User = User;
    type Filters = DashboardFilters;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Activity");
    const DESCRIPTION: Option<&'static str> = Some("Posts and comments written each day.");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let to = today();
        let from = match context.filters().from {
            Some(from) => from.min(to),
            None => to.checked_sub(29.days())?,
        };
        let posts = Trend::count(context.scope::<Post>(Post::query()), Post::created_at)
            .per(Interval::Day)
            .between(from, to)
            .await?;
        let comments = Trend::count(context.scope::<Comment>(Comment::query()), Comment::created_at)
            .per(Interval::Day)
            .between(from, to)
            .await?;
        Ok(ChartWidget::line()
            .trend("Posts", &posts)
            .dataset(Dataset::new("Comments", comments.iter().map(|day| day.aggregate))))
    }
}
