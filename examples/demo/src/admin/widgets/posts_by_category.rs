use halogen::widgets::{ChartWidget, Context, Dataset, Widget};

use crate::admin::dashboard::DashboardFilters;
use crate::models::{Category, Post, User};

/// The published posts of each top-level section, of those the user may list.
pub struct PostsByCategory;

impl Widget for PostsByCategory {
    type User = User;
    type Filters = DashboardFilters;
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Published posts by section");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let sections = Category::query()
            .filter(Category::parent_id.is_null())
            .order_by(Category::name.asc())
            .get()
            .await?;
        let mut counts = Vec::with_capacity(sections.len());
        for section in &sections {
            let count = context
                .scope::<Post>(Post::query())
                .filter(Post::category_id.eq(section.id))
                .filter(Post::published.eq(true))
                .count()
                .await?;
            counts.push(count as f64);
        }
        Ok(ChartWidget::doughnut()
            .labels(sections.into_iter().map(|section| section.name))
            .dataset(Dataset::new("Posts", counts)))
    }
}
