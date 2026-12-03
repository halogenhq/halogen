use halogen::widgets::{ChartWidget, Context, Dataset, Interval, Trend, Widget};

use crate::models::{Post, User};

/// The posts published in each of the last eight weeks, of those the user may list, above the posts.
pub struct PostsPerWeek;

impl Widget for PostsPerWeek {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Published per week");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let days = Trend::count(context.scope::<Post>(Post::query()), Post::published_at)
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
