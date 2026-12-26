use halogen::action::{Actions, DeleteAction};
use halogen::form::{Form, MarkdownEditor, TextInput};
use halogen::table::{SelectFilter, SortDirection, Table, TextColumn};
use halogen::{Icon, ResourcePage};

use crate::admin::actions::{Approve, MarkAsSpam};
use crate::admin::resources::CommentResource;
use crate::models::{Category, Comment, Post};

/// The readers' comments on a section's posts, on the section's Comments page, where the section's
/// editor moderates the whole section at once. The comments belong to the posts, so the page
/// creates none: a `#[has_many_through]` relation only reads, and its header stays empty. A row leads to
/// the comment's own page, where the rest of its thread is.
#[halogen::relation_manager(
    relationship = Category::comments,
    title = "Comments",
    record_title_attribute = Comment::author_name,
    icon = Icon::MessageSquare
)]
impl halogen::RelationManagerHooks for SectionCommentsRelationManager {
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
                TextColumn::relationship(Comment::post, Post::title)
                    .label("Post")
                    .limit(40),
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
            .default_sort(Comment::created_at, SortDirection::Desc)
            .record_url_with(|comment: &Comment| CommentResource::url(ResourcePage::View(&comment.id)).ok())
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Approve>().add::<MarkAsSpam>().add::<DeleteAction>()
    }
}
