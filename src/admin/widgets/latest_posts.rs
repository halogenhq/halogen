use halogen::table::SortDirection;
use halogen::widgets::{Context, TableWidget, Widget};

use crate::admin::dashboard::DashboardFilters;
use crate::admin::resources::PostResource;
use crate::models::{Post, User};

/// The newest posts, in the post resource's own table, of the filters' status, and only the
/// published ones when the filters say so.
pub struct LatestPosts;

impl Widget for LatestPosts {
    type User = User;
    type Filters = DashboardFilters;
    type Content = TableWidget<PostResource>;

    const HEADING: Option<&'static str> = Some("Latest posts");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<TableWidget<PostResource>> {
        let filters = context.filters();
        let mut table = TableWidget::new().default_sort(Post::created_at, SortDirection::Desc);
        if let Some(status) = &filters.status {
            table = table.filter("status", [status.as_str()]);
        }
        if filters.published_only {
            table = table.filter("published", "true");
        }
        Ok(table)
    }
}
