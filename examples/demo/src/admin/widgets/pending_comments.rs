use halogen::table::SortDirection;
use halogen::widgets::{Context, TableWidget, Widget};

use crate::admin::dashboard::DashboardFilters;
use crate::admin::resources::CommentResource;
use crate::models::{Comment, User};

/// The newest comments, in the comments' own table, for a moderator to work through.
pub struct PendingComments;

impl Widget for PendingComments {
    type User = User;
    type Filters = DashboardFilters;
    type Content = TableWidget<CommentResource>;

    const HEADING: Option<&'static str> = Some("Latest comments");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<TableWidget<CommentResource>> {
        Ok(TableWidget::new()
            .default_sort(Comment::created_at, SortDirection::Desc)
            .per_page(5))
    }
}
