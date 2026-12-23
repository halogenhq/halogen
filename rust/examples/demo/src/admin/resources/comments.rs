use std::time::Duration;

use halogen::action::{
    ActionGroup, Actions, BulkActionGroup, BulkActions, DeleteAction, DeleteBulkAction, EditAction, ForceDeleteAction,
    ForceDeleteBulkAction, ResourceUrlAction, RestoreAction, RestoreBulkAction, ViewAction,
};
use halogen::ai::AiAccess;
use halogen::api::ApiAccess;
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, MarkdownEditor, MarkdownEditorTool, Select, TextInput};
use halogen::table::{
    ContainerSize, Count, DateFilter, Group, RecordActionsPosition, RecordClick, SelectColumn, SelectFilter,
    SortDirection, Tab, Table, TableDensity, TextColumn, TrashedFilter,
};
use halogen::widgets::ListUrl;
use halogen::{Badge, Color, Icon, ability};
use laravel::db::Builder;
use laravel::lang;

use crate::admin::actions::{Approve, ApproveSelected, MarkAsSpam, MarkSelectedAsSpam};
use crate::admin::navigation::Desk;
use crate::admin::resources::PostResource;
use crate::events::CommentPosted;
use crate::models::{Comment, CommentPolicy, CommentStatus, Post, Publication, User};

/// Readers' comments, in the moderation queue. A deleted comment goes to the trash, where an editor
/// restores it and an admin deletes it for good.
#[halogen::resource(
    model = Comment,
    policy = CommentPolicy,
    model_label = "comment",
    plural_model_label = "comments",
    navigation_label = "Comments",
    tenant = Publication,
    tenant_ownership_relationship = Comment::post,
    navigation_icon = Icon::MessageSquare,
    navigation_group = Desk::Newsroom,
    navigation_sort = 2,
    record_title_attribute = Comment::author_name,
    soft_deletes = Comment::deleted_at,
    // Two moderators work the queue at once, and an edit never undoes a colleague's decision.
    version = Comment::lock_version
)]
impl halogen::ResourceHooks for CommentResource {
    /// A comment reads with its post, which its title names.
    fn query(query: Builder<Comment>, _user: Option<&User>, _: &()) -> Builder<Comment> {
        query.with(Comment::post)
    }

    /// "Comment by Ada on Rust in the kernel": a reader's name alone doesn't tell one comment from
    /// another, in a delete's confirmation or a bulk action's outcome. A comment read without its
    /// post, as a save leaves it, goes by its reader's name.
    fn record_title(comment: &Comment) -> String {
        match comment.post.try_loaded() {
            Some(post) => {
                lang::get!(
                    "Comment by :author on :post",
                    author = comment.author_name,
                    post = post.title
                )
            }
            None => comment.author_name.clone(),
        }
    }

    /// The comments on the title's posts waiting for a moderator.
    async fn navigation_badge(user: &User, _: &()) -> laravel::Result<Option<Badge>> {
        Self::pending_badge(user).await
    }

    /// The post is searched, since the magazine has thousands, or picked from the posts' own table, where a
    /// moderator narrows them by author, section and date. Readers write Markdown with code
    /// blocks and screenshots of what they ran into, which the website shows from the public disk, and
    /// the website records where a comment came from.
    fn form(form: Form<Comment>) -> Form<Comment> {
        use MarkdownEditorTool::*;

        form.columns(2).components((
            Select::relationship(Comment::post_id, Post::title)
                .label("Post")
                .searchable()
                .table_select::<PostResource>()
                .required(),
            TextInput::new(Comment::author_name)
                .required()
                .max_length(255)
                .column_span(1),
            TextInput::new(Comment::author_email).email().required().column_span(1),
            MarkdownEditor::new(Comment::body)
                .required()
                .max_length(10_000)
                .toolbar_buttons(&[
                    &[Bold, Italic, Link],
                    &[Blockquote, CodeBlock, BulletList, OrderedList],
                    &[AttachFiles],
                    &[Undo, Redo],
                ])
                .file_attachments_directory("comments")
                .max_height("32rem"),
            Select::new(Comment::status).enum_options().required().column_span(1),
            TextInput::new(Comment::ip_address)
                .label("IP address")
                .ip()
                .read_only()
                .column_span(1),
        ))
    }

    /// The queue, newest first, which picks up new comments while a moderator works through it: a
    /// reader's comment as the website announces it, the other moderators' work as they save it, or
    /// where no Reverb server reaches the panel, a poll every 30 seconds, which a moderator pauses.
    /// Moderators paste an exact spam phrase into the search, and moderate from the row's actions,
    /// which lead each row, on comfortable rows that read the comment's two lines, as the reader
    /// formatted them, and take a tap on a phone, where each comment is a card. A click on a row
    /// selects it for the bulk actions, its chevron opens the whole comment under it, and its status
    /// changes right in the row, at once, as the moderator picks another. Spam reads in danger. The
    /// reader's email under their name tells a regular from a spammer who changes names, and the exact
    /// time of a comment shows on hover. The comment takes the room that the other columns leave. A
    /// phone's card leads with the reader, the comment under them, and the status, which the moderator
    /// changes there too, beside the time it arrived.
    fn table(table: Table<Comment>) -> Table<Comment> {
        table
            .columns((
                TextColumn::new(Comment::author_name)
                    .label("Author")
                    .searchable()
                    .description_with(|comment: &Comment| comment.author_email.clone())
                    .card_title(),
                TextColumn::new(Comment::body)
                    .searchable()
                    .markdown()
                    .line_clamp(2)
                    .grow()
                    .card_description()
                    .summarize(Count::new().label("Comments")),
                // What the comment answers, whose headline, stage and writer open beside it before a moderator approves it.
                TextColumn::relationship(Comment::post, Post::title)
                    .label("Post")
                    .limit(40)
                    .peek_with(|post| {
                        post.entry(Post::title)
                            .entry(Post::stage)
                            .relationship(Post::user, User::name)
                    })
                    .card_meta(),
                // A deleted comment waits in the trash, where moderating it means nothing.
                SelectColumn::new(Comment::status)
                    .enum_options()
                    .disabled_with(|comment: &Comment| comment.deleted_at.is_some())
                    .width("8rem")
                    .card_meta(),
                // The groups name the day already, so a narrow list leaves the room to the comment.
                TextColumn::new(Comment::created_at)
                    .label("Received")
                    .since()
                    .date_time_tooltip()
                    .sortable()
                    .visible_from(ContainerSize::Xl5)
                    .card_meta(),
            ))
            .record_actions_position(RecordActionsPosition::BeforeColumns)
            .filters((
                SelectFilter::relationship(Comment::post, Post::title)
                    .label("Post")
                    .searchable()
                    .promoted(),
                // The moderators narrow a burst of spam to the minutes it arrived in.
                DateFilter::new(Comment::created_at).label("Received").time(),
                // The trash, where an editor finds a comment that a moderator deleted by mistake.
                TrashedFilter::new().label("Deleted comments"),
            ))
            .tabs([
                Tab::new("pending")
                    .label("Pending")
                    .icon(Icon::Clock)
                    .filter(Comment::status, CommentStatus::Pending)
                    .badge_count()
                    .badge_color(Color::Warning),
                Tab::new("approved")
                    .label("Approved")
                    .icon(Icon::Check)
                    .filter(Comment::status, CommentStatus::Approved),
                Tab::new("spam")
                    .label("Spam")
                    .icon(Icon::ShieldX)
                    .filter(Comment::status, CommentStatus::Spam)
                    .badge_count()
                    .badge_color(Color::Danger),
            ])
            .default_sort(Comment::created_at, SortDirection::Desc)
            // The queue by the day each comment arrived, the newest day first, each day with how many of its comments the
            // tab holds, those that the moderator hasn't reached yet too.
            .default_group(Group::date(Comment::created_at).label("Received").descending())
            .empty_state_heading("No comments yet")
            .empty_state_description("Comments show here once a reader writes one.")
            .empty_state_icon(Icon::MessageSquare)
            .live_on_channel::<CommentPosted>("comments.{tenant}")
            .poll(Duration::from_secs(30))
            .polling_toggle()
            .without_split_search_terms()
            // The queue is read top-down: the next comments come in as a moderator scrolls past the last.
            .infinite_scroll()
            .max_selectable_records(500)
            .record_click(RecordClick::Select)
            .record_color_with(|comment: &Comment| (comment.status == CommentStatus::Spam).then_some(Color::Danger))
            .expand(Infolist::new().components((TextEntry::new(Comment::body).label("Comment"),)))
            .expand_single()
            .density(TableDensity::Comfortable)
    }

    /// A moderator who opened the list on another tab, or searched it, gets back to the queue with its
    /// count from the header.
    fn index_header_actions(actions: Actions<Self>, _: &()) -> Actions<Self> {
        actions.add_resource_url(
            ResourceUrlAction::new("Pending")
                .label("Pending")
                .url_with(|_user: &User| ListUrl::<Self>::new().tab("pending").url())
                .visible_for(ability!(CommentPolicy::create))
                .count_badge_with(|user: User| async move { Self::pending_badge(&user).await }),
        )
    }

    /// Approve stays beside each comment's menu, as a moderator clears the queue one after the other.
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add_with::<Approve>(|action| action.icon_button())
            .add::<MarkAsSpam>()
            .group(
                ActionGroup::new()
                    .add::<EditAction>()
                    .add::<DeleteAction>()
                    .add::<RestoreAction>()
                    .add::<ForceDeleteAction>(),
            )
    }

    /// A long comment is judged on its page, with its post and its sender in view, and the next one of the tab is a
    /// key away.
    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<Approve>()
            .add::<MarkAsSpam>()
            .add::<ViewAction>()
            .add::<DeleteAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.group(
            BulkActionGroup::new()
                .add::<ApproveSelected>()
                .add::<MarkSelectedAsSpam>()
                .add::<DeleteBulkAction>()
                .add::<RestoreBulkAction>()
                .add::<ForceDeleteBulkAction>(),
        )
    }

    /// A moderator clears the pending queue with an AI client, approving and flagging comments a page
    /// at a time, and deleting the spam once they confirm. A reader's email stays with the moderators.
    fn ai() -> AiAccess<Self> {
        AiAccess::read()
            .update()
            .delete()
            .bulk_action::<ApproveSelected>()
            .bulk_action::<MarkSelectedAsSpam>()
            .bulk_action::<DeleteBulkAction>()
            .without_fields([Comment::author_email])
    }

    /// A moderator's hourly script, on her personal access token, approves the pending comments of
    /// trusted readers in one call and flags the rest.
    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
            .bulk_action::<ApproveSelected>()
            .bulk_action::<MarkSelectedAsSpam>()
    }
}

impl CommentResource {
    /// The count of comments waiting for a moderator, or none when the queue is empty.
    async fn pending_badge(user: &User) -> laravel::Result<Option<Badge>> {
        let pending = Self::scoped_query(user)?
            .filter(Comment::status.eq(CommentStatus::Pending))
            .count()
            .await?;
        Ok((pending > 0).then(|| Badge::new(pending).color(Color::Warning)))
    }
}
