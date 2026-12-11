use halogen::widgets::{Context, TableWidget, Widget};

use crate::admin::resources::PostResource;
use crate::models::User;

/// The records of `PostResource` in its own table, read-only, for the users it lets list them.
#[derive(Widget)]
pub struct RecentPosts;

impl Widget for RecentPosts {
    type User = User;
    type Filters = ();
    type Content = TableWidget<PostResource>;

    const HEADING: Option<&'static str> = Some("Recent Posts");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<TableWidget<PostResource>> {
        Ok(TableWidget::new())
    }
}
