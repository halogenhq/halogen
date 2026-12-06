use std::time::Duration;

use halogen::action::{ActionGroup, Actions, BulkActionGroup, BulkActions, DeleteAction, DeleteBulkAction, EditAction};
use halogen::form::{Form, MarkdownEditor, MarkdownEditorTool, Select, TextInput};
use halogen::table::{
    DateFilter, RecordActionsPosition, SelectFilter, SortDirection, Tab, Table, TableDensity, TextColumn,
};
use halogen::{Badge, Color, HasOptions, Icon};

use crate::admin::actions::{Approve, ApproveSelected, MarkAsSpam, MarkSelectedAsSpam};
use crate::admin::navigation::Desk;
use crate::models::{Comment, CommentPolicy, CommentStatus, Post, User};

/// Readers' comments, in the moderation queue.
#[halogen::resource(
    model = Comment,
    policy = CommentPolicy,
    navigation_icon = Icon::MessageSquare,
    navigation_group = Desk::Newsroom,
    navigation_sort = 2,
    record_title_attribute = Comment::author_name
)]
impl CommentResource {
    /// The comments waiting for a moderator.
    async fn navigation_badge(_user: &User) -> laravel::Result<Option<Badge>> {
        let pending = Comment::query()
            .filter(Comment::status.eq(CommentStatus::Pending))
            .count()
            .await?;
        Ok((pending > 0).then(|| Badge::new(pending).color(Color::Warning)))
    }

    /// The post is searched, since the magazine has thousands. Readers write Markdown with code
    /// blocks, and the website records where a comment came from.
    fn form(form: Form<Comment>) -> Form<Comment> {
        use MarkdownEditorTool::*;

        form.components((
            Select::relationship(Comment::post_id, Post::title)
                .label("Post")
                .searchable()
                .required(),
            TextInput::new(Comment::author_name).required().max_length(255),
            TextInput::new(Comment::author_email).email().required(),
            MarkdownEditor::new(Comment::body)
                .required()
                .max_length(10_000)
                .toolbar_buttons(&[
                    &[Bold, Italic, Link],
                    &[Blockquote, CodeBlock, BulletList, OrderedList],
                    &[Undo, Redo],
                ]),
            Select::new(Comment::status).enum_options().required(),
            TextInput::new(Comment::ip_address).label("IP address").ip().read_only(),
        ))
    }

    /// The queue, newest first, which picks up new comments while a moderator works through it.
    /// Moderators paste an exact spam phrase into the search, and moderate from the row's actions,
    /// which lead each row, on comfortable rows that read the comment's two lines, as the reader
    /// formatted them, and take a tap on a phone. The reader's email under their name tells a
    /// regular from a spammer who changes names, and the exact time of a comment shows on hover.
    fn table(table: Table<Comment>) -> Table<Comment> {
        table
            .columns((
                TextColumn::new(Comment::author_name)
                    .label("Author")
                    .searchable()
                    .description_using(|comment: &Comment| comment.author_email.clone()),
                TextColumn::new(Comment::body).searchable().markdown().line_clamp(2),
                TextColumn::new(Comment::status)
                    .badge()
                    .labels(CommentStatus::options())
                    .colors([
                        (CommentStatus::Approved, Color::Success),
                        (CommentStatus::Spam, Color::Danger),
                    ])
                    .width("8rem"),
                TextColumn::new(Comment::created_at)
                    .label("Received")
                    .since()
                    .date_time_tooltip()
                    .sortable(),
            ))
            .record_actions_position(RecordActionsPosition::BeforeColumns)
            .filters((
                SelectFilter::relationship(Comment::post, Post::title)
                    .label("Post")
                    .searchable(),
                DateFilter::new(Comment::created_at).label("Received"),
            ))
            .tabs([
                Tab::new("pending")
                    .icon(Icon::Clock)
                    .filter(Comment::status, CommentStatus::Pending)
                    .badge_count(),
                Tab::new("approved")
                    .icon(Icon::Check)
                    .filter(Comment::status, CommentStatus::Approved),
                Tab::new("spam")
                    .icon(Icon::ShieldX)
                    .filter(Comment::status, CommentStatus::Spam)
                    .badge_count(),
            ])
            .default_sort(Comment::created_at, SortDirection::Desc)
            .empty_state_heading("No comments yet")
            .empty_state_description("Comments show here once a reader writes one.")
            .empty_state_icon(Icon::MessageSquare)
            .poll(Duration::from_secs(30))
            .split_search_terms(false)
            .max_selectable_records(500)
            .without_record_url()
            .density(TableDensity::Comfortable)
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .group(ActionGroup::new().button_group().add::<Approve>().add::<MarkAsSpam>())
            .group(ActionGroup::new().add::<EditAction>().add::<DeleteAction>())
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.group(
            BulkActionGroup::new()
                .add::<ApproveSelected>()
                .add::<MarkSelectedAsSpam>()
                .add::<DeleteBulkAction>(),
        )
    }
}
