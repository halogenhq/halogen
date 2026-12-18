use halogen::i18n::Catalog;
use halogen::table::SortDirection;
use halogen::widgets::{Context, TableWidget, Widget};

use crate::admin::dashboard::DashboardFilters;
use crate::admin::newsroom::Newsroom;
use crate::admin::resources::CommentResource;
use crate::models::{Comment, User};

/// The comments waiting for a moderator, newest first, in the moderation queue's own table, with its
/// row actions, so that a moderator approves one from the dashboard as from the queue.
#[derive(Widget)]
pub struct PendingComments;

impl Widget for PendingComments {
    type User = User;
    type Filters = DashboardFilters;
    type Content = TableWidget<CommentResource>;

    fn heading(_context: &Context<'_, Self>) -> Option<String> {
        Some(Newsroom::PendingComments.message())
    }

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<TableWidget<CommentResource>> {
        Ok(TableWidget::new()
            .tab("pending")
            .default_sort(Comment::created_at, SortDirection::Desc)
            .record_actions())
    }
}
