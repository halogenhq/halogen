use halogen::Icon;
use halogen::action::{Actions, DeleteAction};
use halogen::form::{Form, MarkdownEditor, TextInput};
use halogen::relation_manager::HeaderActions;
use halogen::table::{SelectFilter, Table, TextColumn};

use crate::admin::actions::{Approve, MarkAsSpam, add_comment};
use crate::models::{Comment, Post};

/// A post's comments, on the post's Comments page: the moderators work through one post's thread
/// there, approving or marking each comment as spam, as the comment queue does across every post.
/// The page is the post's, which every member of staff may view, and `CommentPolicy` decides who
/// moderates. A moderator files a comment on the comments' create page, which asks for the reader's
/// email: the thread's header links to it, as the post's View page does, and creates none itself.
#[halogen::relation_manager(
    relationship = Post::comments,
    title = "Comments",
    record_title_attribute = Comment::author_name,
    icon = Icon::MessageSquare
)]
impl halogen::RelationManagerHooks for CommentsRelationManager {
    fn form(form: Form<Comment>) -> Form<Comment> {
        form.components((
            TextInput::new(Comment::author_name)
                .label("Author")
                .required()
                .max_length(255),
            MarkdownEditor::new(Comment::body).required(),
        ))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table
            .columns((
                TextColumn::new(Comment::author_name).label("Author").searchable(),
                TextColumn::new(Comment::body)
                    .searchable()
                    .markdown()
                    .line_clamp(2)
                    .grow(),
                TextColumn::new(Comment::status).badge().enum_labels().enum_colors(),
                TextColumn::new(Comment::created_at)
                    .label("Received")
                    .since()
                    .sortable(),
            ))
            .filters([SelectFilter::new(Comment::status).enum_options()])
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add_owner_url(add_comment())
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Approve>().add::<MarkAsSpam>().add::<DeleteAction>()
    }
}
