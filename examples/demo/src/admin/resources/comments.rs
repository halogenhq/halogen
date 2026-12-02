use halogen::Icon;
use halogen::form::{Form, Select, Step, Textarea, Wizard};
use halogen::table::{Table, TextColumn};

use crate::models::{Comment, CommentPolicy, Post};

#[halogen::resource(model = Comment, policy = CommentPolicy, navigation_icon = Icon::MessageSquare, record_title_attribute = "body")]
impl CommentResource {
    /// A comment is written in two steps: the post, which the server checks before the body opens,
    /// then the body.
    fn form(form: Form<Comment>) -> Form<Comment> {
        form.components((Wizard::new()
            .step(
                Step::new("Post")
                    .description("Which post the comment is on.")
                    .icon(Icon::Newspaper)
                    .schema((Select::relationship(Comment::post_id, Post::title)
                        .label("Post")
                        .required(),)),
            )
            .step(
                Step::new("Comment")
                    .icon(Icon::MessageSquare)
                    .schema((Textarea::new(Comment::body).required().max_length(2_000),)),
            ),))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table.columns((
            TextColumn::new(Comment::body).searchable(),
            TextColumn::new(Comment::created_at)
                .date_time()
                .label("Created")
                .sortable(),
        ))
    }
}
