use halogen::action::{Actions, DeleteAction};
use halogen::form::{Form, MarkdownEditor, TextInput};
use halogen::relation_manager::HeaderActions;
use halogen::table::{SelectFilter, Table, TextColumn};
use halogen::{HasColor, HasOptions, Icon};

use crate::admin::actions::{Approve, MarkAsSpam};
use crate::admin::newsroom::Newsroom;
use crate::models::{Comment, CommentStatus, Post};

/// A post's comments, on the post's Comments page: the moderators work through one post's thread
/// there, approving or marking each comment as spam, as the comment queue does across every post.
/// The page is the post's, which every member of staff may view, and `CommentPolicy` decides who
/// moderates. A moderator files a comment from the post's View page, on the comments' create page,
/// which asks for the reader's email, so the thread's header creates none.
#[halogen::relation_manager(
    relationship = Post::comments,
    title = Newsroom::PostComments,
    record_title_attribute = Comment::author_name,
    icon = Icon::MessageSquare
)]
impl halogen::RelationManagerHooks for CommentsRelationManager {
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
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Approve>().add::<MarkAsSpam>().add::<DeleteAction>()
    }
}
