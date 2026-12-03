use halogen::widgets::{ChartWidget, Context, Dataset, Interval, Trend, Widget};

use crate::models::{Post, User};

/// The posts published in each of the last eight weeks, above the posts: those the user may list, or
/// their own while the list's "My posts" toggle is on.
pub struct PostsPerWeek;

impl Widget for PostsPerWeek {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Published per week");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        // An unpublished post keeps its publication time, but no longer counts as published.
        let posts = context.scope::<Post>(Post::query()).filter(Post::published.eq(true));
        let mine = context
            .table_query()
            .and_then(|query| query.filters.get("mine"))
            .is_some_and(|mine| mine.is_on());
        let posts = posts.when(mine, |posts| posts.filter(Post::user_id.eq(context.user().id)));
        let days = Trend::count(posts, Post::published_at)
            .per(Interval::Day)
            .last(8 * 7)
            .await?;
        let weeks = days.chunks(7);
        Ok(ChartWidget::bar()
            .labels(weeks.clone().map(|week| week[0].date.clone()))
            .dataset(Dataset::new(
                "Posts",
                weeks.map(|week| week.iter().map(|day| day.aggregate).sum()),
            )))
    }
}
