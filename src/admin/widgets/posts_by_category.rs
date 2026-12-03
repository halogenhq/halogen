use halogen::widgets::{ChartWidget, Context, Dataset, Widget};
use laravel::time::{Timestamp, civil};

use crate::admin::dashboard::DashboardFilters;
use crate::models::{Category, Post, User};

/// The published posts of each top-level section, of those that the user may list: all of them, or
/// those published on the days that the filters name.
pub struct PostsByCategory;

impl Widget for PostsByCategory {
    type User = User;
    type Filters = DashboardFilters;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Published posts by section");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let filters = context.filters();
        let days = match (filters.from, filters.to) {
            (None, None) => None,
            _ => {
                let (from, to) = filters.days()?;
                Some((start_of(from)?, start_of(to.tomorrow()?)?))
            }
        };
        let sections = Category::query()
            .filter(Category::parent_id.is_null())
            .order_by(Category::name.asc())
            .get()
            .await?;
        let mut counts = Vec::with_capacity(sections.len());
        for section in &sections {
            let posts = context
                .scope::<Post>(Post::query())
                .filter(Post::category_id.eq(section.id))
                .filter(Post::published.eq(true));
            let posts = match days {
                Some((from, to)) => posts.filter(Post::published_at.ge(from) & Post::published_at.lt(to)),
                None => posts,
            };
            counts.push(posts.count().await? as f64);
        }
        Ok(ChartWidget::doughnut()
            .labels(sections.into_iter().map(|section| section.name))
            .dataset(Dataset::new("Posts", counts)))
    }
}

fn start_of(day: civil::Date) -> laravel::Result<Timestamp> {
    Ok(day.at(0, 0, 0, 0).in_tz("UTC")?.timestamp())
}
