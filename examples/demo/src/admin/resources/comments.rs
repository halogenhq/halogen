use halogen::form::{Form, MarkdownEditor, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Color, HasOptions, Icon};

use crate::models::{Comment, CommentPolicy, CommentStatus, Post};

/// Readers' comments, in the moderation queue.
#[halogen::resource(
    model = Comment,
    policy = CommentPolicy,
    navigation_icon = Icon::MessageSquare,
    navigation_group = "Newsroom",
    navigation_sort = 2,
    record_title_attribute = "author_name"
)]
impl CommentResource {
    fn form(form: Form<Comment>) -> Form<Comment> {
        form.components((
            Select::relationship(Comment::post_id, Post::title)
                .label("Post")
                .searchable()
                .required(),
            TextInput::new(Comment::author_name).required().max_length(255),
            TextInput::new(Comment::author_email).email().required(),
            MarkdownEditor::new(Comment::body).required(),
            Select::new(Comment::status).enum_options().required(),
        ))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table.columns((
            TextColumn::new(Comment::author_name).searchable(),
            TextColumn::new(Comment::body).searchable().line_clamp(2),
            TextColumn::new(Comment::status)
                .badge()
                .labels(CommentStatus::options())
                .colors([
                    (CommentStatus::Approved, Color::Success),
                    (CommentStatus::Spam, Color::Danger),
                ]),
            TextColumn::new(Comment::created_at).since().sortable(),
        ))
    }
}
