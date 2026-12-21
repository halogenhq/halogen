use halogen::action::{Actions, DeleteAction};
use halogen::form::{Form, MarkdownEditor, TextInput};
use halogen::table::{SelectFilter, SortDirection, Table, TextColumn};
use halogen::{HasColor, HasOptions, Icon};

use crate::admin::actions::{Approve, MarkAsSpam};
use crate::admin::newsroom::Newsroom;
use crate::models::{Category, Comment, CommentStatus, Post};

/// The readers' comments on a section's posts, on the section's Comments page, where the section's
/// editor moderates the whole section at once. The comments belong to the posts, so the page
/// creates none: a `#[has_many_through]` relation only reads, and its header stays empty.
#[halogen::relation_manager(
    relationship = Category::comments,
    title = Newsroom::CommentsNavigation,
    record_title_attribute = Comment::author_name,
    icon = Icon::MessageSquare
)]
impl halogen::RelationManagerHooks for SectionCommentsRelationManager {
    fn form(form: Form<Comment>) -> Form<Comment> {
        form.components((
            TextInput::new(Comment::author_name)
                .label(Newsroom::CommentAuthor)
                .required()
                .max_length(255),
            MarkdownEditor::new(Comment::body).required(),
        ))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table
            .columns((
                TextColumn::new(Comment::author_name)
                    .label(Newsroom::CommentAuthor)
                    .searchable(),
                TextColumn::relationship(Comment::post, Post::title)
                    .label(Newsroom::CommentPost)
                    .limit(40),
                TextColumn::new(Comment::body)
                    .searchable()
                    .markdown()
                    .line_clamp(2)
                    .grow(),
                TextColumn::new(Comment::status)
                    .badge()
                    .labels(CommentStatus::options())
                    .colors(CommentStatus::colors()),
                TextColumn::new(Comment::created_at)
                    .label(Newsroom::CommentReceived)
                    .since()
                    .sortable(),
            ))
            .filters((SelectFilter::new(Comment::status).options(CommentStatus::options()),))
            .default_sort(Comment::created_at, SortDirection::Desc)
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Approve>().add::<MarkAsSpam>().add::<DeleteAction>()
    }
}
