use std::time::Duration;

use halogen::action::{
    ActionGroup, Actions, BulkActions, DeleteAction, DeleteBulkAction, EditAction, ResourceUrlAction,
};
use halogen::ai::AiAccess;
use halogen::api::ApiAccess;
use halogen::entries::{IconEntry, ImageEntry, Infolist, InfolistActions, RepeatableEntry, TextEntry};
use halogen::events::{RecordCreated, RecordUpdated};
use halogen::export::{ExportAction, ExportColumn};
use halogen::form::{
    AspectRatio, Checkbox, DatePicker, DateTimePicker, Derive, FileUpload, Flex, Form, FormActions, FormData, Grid,
    Group, Hidden, ImageDimensions, Operation, Radio, RichEditor, RichEditorNode, RichEditorTool, Section, Select,
    Slot, Text, TextInput, Textarea, Toggle, ToggleButtons, ToolbarButtonGroup, ToolbarItem, field,
};
use halogen::i18n::{Catalog, Label};
use halogen::import::{ImportAction, ImportColumn};
use halogen::rich_content::Mentions;
use halogen::schema::PageHeading;
use halogen::table::{
    Alignment, CheckboxColumn, ColumnGroup, ColumnManagerLayout, ContainerSize, DateFilter, FiltersGrid, FiltersLayout,
    FontFamily, FontWeight, IconColumn, ImageColumn, Indicator, Is, QueryFilter, Responsive, SearchMode, SelectColumn,
    SelectFilter, Sort, Sum, Tab, Table, TernaryFilter, TextColumn, TextInputColumn, TextSize, ToggleColumn,
};
use halogen::widgets::{ListUrl, WidgetPage, Widgets};
use halogen::{
    Color, HasColor, HasDescription, HasIcon, HasOptions, Icon, Notification, NotificationAction, RecordLessPage,
    ResourceConfiguration, ResourcePage, Status, SubNavigation, Width, ability,
};
use laravel::db::Builder;
use laravel::event::{Event, listener};
use laravel::storage;
use laravel::time::{Dates, Timestamp, ToSpan, civil};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::admin::actions::{
    ChangeAuthor, CopyCategoryToSelected, Feature, Publish, PublishNow, PublishSelected, SubmitForReview,
    SyncPartnerFeed, add_comment, open_original, preview_post,
};
use crate::admin::blocks::MeetupCard;
use crate::admin::navigation::Desk;
use crate::admin::newsroom::Newsroom;
use crate::admin::pages::SeoPreviewPage;
use crate::admin::relation_managers::{CommentsRelationManager, TagsRelationManager};
use crate::admin::resources::TagResource;
use crate::admin::widgets::PostsPerWeek;
use crate::jobs::ReindexPost;
use crate::models::{
    Category, CategoryPolicy, Comment, Issue, Post, PostPolicy, PostTagPolicy, Publication, Role, Stage, Tag, User,
    Visibility,
};

/// The "Reading time" filter's form: the shortest and the longest read, in minutes, which an editor
/// sets to fill a newsletter's slot for a quick read or a weekend long read.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ReadingTime {
    /// The shortest read: any, unless set.
    pub min: Option<i32>,
    /// The longest read: any, unless set.
    pub max: Option<i32>,
}

/// The shelves that the staff panel lists posts on: every post, and the archive, the posts published
/// more than 90 days ago, which editors go back to for corrections and search updates. A post starts
/// on the whole shelf, so the archive creates none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shelf {
    #[default]
    All,
    Archived,
}

impl ResourceConfiguration for Shelf {
    fn slug(&self) -> Option<&str> {
        match self {
            Self::All => None,
            Self::Archived => Some("archived-posts"),
        }
    }

    fn plural_model_label(&self) -> Option<Label> {
        match self {
            Self::All => None,
            Self::Archived => Some(Newsroom::ArchivedPosts.into()),
        }
    }

    fn navigation_label(&self) -> Option<Label> {
        self.plural_model_label()
    }

    fn navigation_icon(&self) -> Option<Icon> {
        match self {
            Self::All => None,
            Self::Archived => Some(Icon::Archive),
        }
    }

    fn has_create_page(&self) -> bool {
        *self == Self::All
    }
}

/// The magazine's articles, from pitch to publication. Writers reach only their own; an editor and the
/// writer co-edit a post, so each save counts in `lock_version`, and talk it over in its review thread,
/// where a mention notifies only those who may read the post. Its list is the widest, so its pages
/// take the window's whole width. A post's edit page saves on its own five seconds after the writer
/// stops typing, so that a long piece is never lost to a closed tab.
#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    model_label = Newsroom::PostsModel,
    plural_model_label = Newsroom::PostsPlural,
    navigation_label = Newsroom::PostsNavigation,
    tenant = Publication,
    tenant_ownership_relationship = Post::publication_id,
    discussions,
    version = Post::lock_version,
    navigation_icon = Icon::Newspaper,
    navigation_group = Desk::Newsroom,
    navigation_sort = 1,
    record_title_attribute = Post::title,
    max_content_width = Width::Full,
    autosave = Duration::from_secs(5),
    globally_searchable_attributes = [Post::title, Post::excerpt],
    configuration = Shelf
)]
impl halogen::ResourceHooks for PostResource {
    /// Authors and contributors reach only their own posts: anyone else's is a 404 to them. The
    /// calendar and the global search keep to it too. The archive holds the posts published more
    /// than 90 days ago.
    fn query(query: Builder<Post>, user: Option<&User>, shelf: &Shelf) -> Builder<Post> {
        let Some(user) = user else {
            return halogen::reaches_nothing(query);
        };
        let query = query.when(user.role.is_writer(), |query| query.filter(Post::user_id.eq(user.id)));
        match shelf {
            Shelf::All => query,
            Shelf::Archived => query
                .filter(Post::published.eq(true))
                .filter(Post::published_at.lt(Timestamp::now().minus(90.days()))),
        }
    }

    /// The list says which shelf it shows under its title. The hook reads no post, so a post's edit and
    /// View pages keep their default heading and load no post for it.
    async fn page_heading(page: RecordLessPage, _user: &User, shelf: &Shelf) -> laravel::Result<PageHeading> {
        let subheading = match (page, shelf) {
            (RecordLessPage::Index, Shelf::All) => Some(Newsroom::PostsSubheading.message()),
            (RecordLessPage::Index, Shelf::Archived) => Some(Newsroom::ArchivedPostsSubheading.message()),
            (RecordLessPage::Create, _) => None,
        };
        Ok(PageHeading {
            subheading,
            ..PageHeading::default()
        })
    }

    /// The details of a post that the global search finds: who wrote it and where it runs, which tell
    /// apart two drafts on the same subject.
    fn modify_global_search_query(query: Builder<Post>, _search: &str) -> Builder<Post> {
        query.with((Post::user, Post::category))
    }

    fn global_search_result_details(post: &Post) -> Vec<(Label, String)> {
        let category = post
            .category
            .as_ref()
            .map_or_else(|| Newsroom::Uncategorized.message(), |category| category.name.clone());
        vec![
            (Newsroom::Author.into(), post.user.name.clone()),
            (Newsroom::Category.into(), category),
        ]
    }

    /// A writer starts no draft past their `MAX_DRAFTS`; the editors' drafts are the magazine's own.
    async fn before_create(_input: &(), user: &User) -> laravel::Result<()> {
        if !user.role.is_writer() {
            return Ok(());
        }
        let drafts = Post::query()
            .filter(Post::user_id.eq(user.id))
            .filter(Post::published.eq(false))
            .count()
            .await?;
        if drafts >= Self::MAX_DRAFTS {
            return Err(laravel::abort_with(
                409,
                format!("You have {drafts} drafts. Publish or delete one before starting another."),
            ));
        }
        Ok(())
    }

    async fn after_create(post: &Post, _input: &(), _user: &User) -> laravel::Result<()> {
        unique_slug(post).await
    }

    /// Sees the post as it was before the save.
    async fn before_save(post: &Post, _input: &(), user: &User) -> laravel::Result<()> {
        if user.role.is_writer() && post.published {
            return Err(laravel::abort_with(
                409,
                "An editor changes a post once it's published.",
            ));
        }
        Ok(())
    }

    /// The model's hooks derive the slug from the title as they write, so only the saved post tells
    /// whether it's taken. The panel's transaction rolls the write back when it is, and with it the
    /// activity log's entry and the reindex that a save starts.
    async fn after_save(post: &Post, _input: &(), _user: &User) -> laravel::Result<()> {
        unique_slug(post).await?;
        ReindexPost { post_id: post.id }.dispatch().await?;
        Ok(())
    }

    /// A post that an editor publishes without a date goes out now.
    async fn mutate_before_create(data: &mut FormData<Post>, _input: &(), _user: &User) -> laravel::Result<()> {
        publish_now(data);
        Ok(())
    }

    async fn mutate_before_save(
        data: &mut FormData<Post>,
        _post: &Post,
        _input: &(),
        _user: &User,
    ) -> laravel::Result<()> {
        publish_now(data);
        Ok(())
    }

    /// A post without a reading time opens with an estimate from its words, which a save keeps.
    async fn mutate_before_fill(data: &mut FormData<Post>, post: &Post, _user: &User) -> laravel::Result<()> {
        if data.get(Post::reading_time) == Some(None) {
            data.insert(Post::reading_time, Some(reading_time(post)));
        }
        Ok(())
    }

    /// A save of a live post tells whoever saved it that readers see it at once.
    fn saved_notification(post: &Post) -> Option<Notification> {
        let body = if post.published {
            format!("{} is live: readers see this version now.", post.title)
        } else {
            post.title.clone()
        };
        let toast = Notification::new("Post saved").status(Status::Success).body(body);
        Some(match Self::url(ResourcePage::View(&post.id)) {
            Ok(view) => toast.actions([NotificationAction::new("View").url(view)]),
            Err(_) => toast,
        })
    }

    /// The licensed cover of a deleted post leaves the private disk.
    async fn after_delete(post: &Post, _user: &User) -> laravel::Result<()> {
        if let Some(cover) = &post.cover {
            storage::disk("local")?.delete(cover).await?;
        }
        Ok(())
    }

    /// A long piece is written in a wide column, beside an aside that keeps when and where it runs
    /// in view, and the form lists its sections first, so that the writer jumps to them.
    fn form(form: Form<Post>) -> Form<Post> {
        form.table_of_contents().components((
            // The policy sees a post as it was before the write, so it can't stop a writer from
            // naming someone else: a new post's author is the staff member who creates it. The edit
            // page shows whose post it is, and Change author hands it over.
            Hidden::fill_on_create(Post::user_id, |user: &User| user.id),
            // Side by side once the form has 48 rem: the aside's 320 px leave the writing column a readable
            // measure of about 66 characters, as on a desk's 1440 px screen beside the sidebar.
            Flex::new().from(ContainerSize::Xl3).schema((
                Section::new(Newsroom::PostContent).schema((
                    Select::relationship(Post::user_id, User::name)
                        .label(Newsroom::PostAuthor)
                        .hidden_on(Operation::Create)
                        .read_only(),
                    TextInput::new(Post::title)
                        .label(Newsroom::PostTitle)
                        .required()
                        .max_length(255)
                        .autofocus(),
                    Grid::new().schema((
                        ToggleButtons::new(Post::stage)
                            .label(Newsroom::PostStage)
                            .options(Stage::options())
                            .colors(Stage::colors())
                            .icons(Stage::icons())
                            .default(Stage::Draft)
                            .grouped(),
                        // An editor tags a post with a topic the magazine hasn't covered yet without leaving it.
                        Select::belongs_to_many(Post::tags, Tag::name)
                            .label(Newsroom::PostTags)
                            .create_option_form(),
                    )),
                    // An editor files a contributor's post: they see its category but list none to choose.
                    Grid::new().schema((
                        Select::relationship(Post::category_id, Category::name)
                            .label(Newsroom::PostCategory)
                            .editable_for(ability!(CategoryPolicy::view_any)),
                        Select::new(Post::subcategory_id)
                            .label(Newsroom::PostSubcategory)
                            .options_with(Post::category_id, subcategories)
                            .editable_for(ability!(CategoryPolicy::view_any)),
                    )),
                    // Writers see the reviewer an editor chose but can't change it. Only verified staff
                    // review, found by name or email, and the editor tells them apart by their portraits.
                    Select::relationship(Post::reviewer_id, User::name)
                        .label(Newsroom::PostReviewer)
                        .editable_for(ability!(PostPolicy::assign_reviewer))
                        .query_with(|query, _user: &User| query.filter(User::email_verified_at.is_not_null()))
                        .searchable_columns([User::name, User::email])
                        .option_label_with(|reviewer: &User| format!("{} ({})", reviewer.name, reviewer.email))
                        .option_image_with(User::avatar_url)
                        .visible_when(field(Post::stage).is_in(["in_review", "ready"])),
                    Textarea::new(Post::excerpt)
                        .label(Newsroom::PostExcerpt)
                        .rows(3)
                        .autosize()
                        .max_length(500)
                        .required_if(Post::stage, Stage::Ready)
                        .helper_text(Newsroom::PostExcerptHelp)
                        .below_content(Slot::character_count())
                        .column_span_full(),
                    // The title is the page's `h1`, so headings start at `h2`. A review's benchmarks go in a table, its
                    // pros and cons side by side, its FAQ in collapsible sections, and a sponsor's disclosure in small
                    // print. A meetup's write-up invites readers to the next one with its card, and a writer asks a
                    // colleague to check a passage with an @-mention. Images stay on the private disk. During review,
                    // the writer and the editor write the article together, each seeing the other's caret and the
                    // images the other attaches, in a draft that reaches the post only when one of them saves. Once
                    // the editor passes it as ready, the copy is frozen: changing it takes the post back to review.
                    RichEditor::new(Post::content)
                        .label(Newsroom::PostContent)
                        .collaborative()
                        .disabled_when(field(Post::stage).eq("ready"))
                        .hint(Newsroom::PostContentLocked)
                        .toolbar_buttons::<ToolbarItem>(&[
                            &[
                                RichEditorTool::Bold.into(),
                                RichEditorTool::Italic.into(),
                                RichEditorTool::Strike.into(),
                                RichEditorTool::Code.into(),
                                RichEditorTool::Highlight.into(),
                                RichEditorTool::Small.into(),
                                RichEditorTool::Link.into(),
                            ],
                            &[
                                ToolbarButtonGroup::new(
                                    Newsroom::PostHeadingTools,
                                    [RichEditorTool::H2, RichEditorTool::H3, RichEditorTool::H4],
                                )
                                .textual_buttons()
                                .into(),
                                RichEditorTool::Lead.into(),
                            ],
                            &[
                                RichEditorTool::Blockquote.into(),
                                RichEditorTool::CodeBlock.into(),
                                RichEditorTool::BulletList.into(),
                                RichEditorTool::OrderedList.into(),
                            ],
                            &[
                                RichEditorTool::Table.into(),
                                RichEditorTool::Grid.into(),
                                RichEditorTool::Details.into(),
                                RichEditorTool::AttachFiles.into(),
                                RichEditorTool::CustomBlocks.into(),
                            ],
                            &[RichEditorTool::Undo.into(), RichEditorTool::Redo.into()],
                        ])
                        .floating_toolbars([
                            (
                                RichEditorNode::Table,
                                &[
                                    RichEditorTool::TableAddColumnAfter,
                                    RichEditorTool::TableDeleteColumn,
                                    RichEditorTool::TableAddRowAfter,
                                    RichEditorTool::TableDeleteRow,
                                    RichEditorTool::TableToggleHeaderRow,
                                    RichEditorTool::TableDelete,
                                ][..],
                            ),
                            (
                                RichEditorNode::Grid,
                                &[
                                    RichEditorTool::GridAddColumnAfter,
                                    RichEditorTool::GridDeleteColumn,
                                    RichEditorTool::GridDelete,
                                ][..],
                            ),
                        ])
                        .custom_block::<MeetupCard>()
                        .mentions(Mentions::new(User::name).searchable_columns([User::name, User::email]))
                        .min_height("20rem")
                        .resizable_images()
                        .file_attachments_disk("local")
                        .file_attachments_directory("posts")
                        .file_attachments_accepted_file_types(["image/jpeg", "image/png", "image/webp"])
                        .file_attachments_max_size(4_096)
                        .column_span_full(),
                    // Covers are licensed: the `local` disk is private, and the previews use signed URLs that
                    // expire. The website's cover slot is 16:9 and 640 pixels wide.
                    FileUpload::new(Post::cover)
                        .label(Newsroom::PostCover)
                        .image()
                        .disk("local")
                        .directory("covers")
                        .accepted_file_types(["image/jpeg", "image/png", "image/webp"])
                        .max_size(2_048)
                        .image_aspect_ratio(AspectRatio::new(16, 9))
                        .image_dimensions(ImageDimensions::new().min_width(640))
                        .column_span_full(),
                    Checkbox::new(Post::cover_licensed)
                        .label(Newsroom::PostCoverLicensed)
                        .helper_text(Newsroom::PostCoverLicensedHelp)
                        .accepted()
                        .visible_when(field(Post::cover).filled()),
                    TextInput::new(Post::reading_time)
                        .label(Newsroom::PostReadingTime)
                        .min_value(1)
                        .max_value(600)
                        .suffix(Newsroom::Minutes),
                    // Đồng, read and grouped as the staff member's language writes them.
                    TextInput::new(Post::fee)
                        .label(Newsroom::PostFee)
                        .money("VND")
                        .min_value(0)
                        .helper_text(Newsroom::PostFeeHelp)
                        .visible_for(ability!(PostPolicy::view_fee)),
                    TextEntry::new(Post::created_at)
                        .label(Newsroom::PostCreated)
                        .date_time()
                        .hidden_on(Operation::Create),
                    TextEntry::computed("word_count", word_count)
                        .label(Newsroom::PostWords)
                        .hidden_on(Operation::Create),
                )),
                Group::new().without_grow().schema((
                    // A contributor sees whether and when the post is out, and an editor publishes it, at
                    // once from the section's header.
                    Section::new(Newsroom::PostPublishing)
                        .description(Newsroom::PublishingDescription)
                        .icon(Icon::Send)
                        .compact()
                        .collapsible()
                        .header_actions(FormActions::new().add::<PublishNow>())
                        .schema((
                            Toggle::new(Post::published)
                                .label(Newsroom::PostPublished)
                                .on_icon(Icon::Eye)
                                .off_icon(Icon::EyeOff)
                                .on_color(Color::Success)
                                .editable_for(ability!(PostPolicy::publish_posts)),
                            DateTimePicker::new(Post::published_at)
                                .label(Newsroom::PostPublishedAt)
                                .min_date(Self::FOUNDED_ON)
                                .visible_when(field(Post::published).is_true())
                                .editable_for(ability!(PostPolicy::publish_posts)),
                            DatePicker::new(Post::expires_on)
                                .label(Newsroom::PostExpiresOn)
                                .helper_text(Newsroom::PostExpiresOnHelp),
                            Radio::new(Post::visibility)
                                .label(Newsroom::PostVisibility)
                                .enum_options()
                                .descriptions(Visibility::descriptions())
                                .default(Visibility::Public)
                                .inline(),
                            Radio::new(Post::comments_enabled)
                                .boolean()
                                .default(true)
                                .label(Newsroom::PostComments),
                            Checkbox::new(Post::featured)
                                .label(Newsroom::PostFeatured)
                                .helper_text(Newsroom::PostFeaturedHelp)
                                .visible_for(ability!(PostPolicy::feature)),
                        )),
                    Section::new(Newsroom::PostSearchEngines)
                        .icon(Icon::Search)
                        .compact()
                        .collapsed()
                        .schema((
                            TextInput::new(Post::seo_title)
                                .label(Newsroom::SeoTitle)
                                .derive_from(Post::title, Derive::Copy)
                                .max_length(255)
                                .helper_text(Newsroom::SeoTitleHelp),
                            TextInput::new(Post::canonical_url)
                                .label(Newsroom::CanonicalUrl)
                                .url()
                                .disabled()
                                .hint(Text::markdown("Set on **import**"))
                                .hint_color(Color::Info)
                                .hint_icon(Icon::Lock)
                                .hint_icon_tooltip(Newsroom::CanonicalUrlTooltip),
                        )),
                )),
            )),
        ))
    }

    /// The View page shows the post rather than its form: its author and tags through their
    /// relations, its stage as a badge and its dates in the reader's time zone. Its activity and
    /// comments load once their section shows.
    fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
        infolist.components((
            TextEntry::new(Post::title)
                .label(Newsroom::PostTitle)
                .hidden_label()
                .size(TextSize::Large)
                .weight(FontWeight::SemiBold)
                .column_span_full(),
            // The post's short facts read across the page, as a property list, rather than down it.
            Grid::new().columns(3).column_span_full().schema((
                TextEntry::relationship(Post::user, User::name)
                    .label(Newsroom::PostAuthor)
                    .suffix_action::<ChangeAuthor>(),
                TextEntry::new(Post::stage)
                    .label(Newsroom::PostStage)
                    .badge()
                    .labels(Stage::options())
                    .colors(Stage::colors()),
                TextEntry::relationship(Post::tags, Tag::handle)
                    .label(Newsroom::PostTags)
                    .badge()
                    .prefix("#")
                    .limit_list(5)
                    .expandable_limited_list()
                    .placeholder(Newsroom::NoTags),
                IconEntry::new(Post::published).label(Newsroom::PostPublished).boolean(),
                // The lock or the globe beside Private or Public.
                IconEntry::new(Post::visibility)
                    .label(Newsroom::PostVisibility)
                    .icons(Visibility::icons())
                    .colors(Visibility::colors())
                    .labels(Visibility::options()),
            )),
            TextEntry::new(Post::excerpt)
                .label(Newsroom::PostExcerpt)
                .line_clamp(3)
                .placeholder(Newsroom::NoExcerpt)
                .column_span_full(),
            // The server sanitizes the article with the rich editor's allow-list, so a `<script>` that
            // reached the database never runs on the page.
            // The editor stores the article's images on the private `local` disk, so each shows by a
            // signed URL.
            TextEntry::new(Post::content)
                .html()
                .file_attachments_disk("local")
                .label(Newsroom::Article)
                .placeholder(Newsroom::NotWritten)
                .column_span_full(),
            // The `local` disk is private: the cover shows by a signed URL that expires, and a cover
            // that a storage cleanup removed shows as no cover.
            ImageEntry::new(Post::cover)
                .label(Newsroom::PostCover)
                .alt(Newsroom::PostCover)
                .disk("local")
                .check_file_existence()
                .placeholder(Newsroom::NoCover)
                .column_span_full(),
            Grid::new().columns(3).column_span_full().schema((
                TextEntry::new(Post::seo_title)
                    .label(Newsroom::SeoTitle)
                    .limit(60)
                    .placeholder(Newsroom::SeoTitlePlaceholder),
                TextEntry::new(Post::slug)
                    .label(Newsroom::PostSlug)
                    .font_family(FontFamily::Mono)
                    .copyable(),
                TextEntry::new(Post::canonical_url)
                    .label(Newsroom::CanonicalUrl)
                    .placeholder(Newsroom::WrittenHere)
                    .copyable()
                    .suffix_url_action(open_original()),
            )),
            // Only the admins who pay the writers see what a post earns, and the others never receive it.
            Section::new(Newsroom::PostFee)
                .description(Newsroom::FeeDescription)
                .visible_for(ability!(PostPolicy::view_fee))
                .schema((TextEntry::new(Post::fee)
                    .label(Newsroom::PostFee)
                    .money("VND")
                    .locale("vi-VN")
                    .placeholder(Newsroom::NoFee),)),
            Section::new(Newsroom::PostPublishing)
                .header_actions(InfolistActions::new().add::<Publish>())
                .columns(3)
                .schema((
                    TextEntry::new(Post::published_at)
                        .label(Newsroom::PostPublishedAt)
                        .since()
                        .date_time_tooltip()
                        .placeholder(Newsroom::NotPublished),
                    TextEntry::new(Post::expires_on)
                        .label(Newsroom::PostExpiresOn)
                        .date()
                        .placeholder(Newsroom::Never),
                    TextEntry::new(Post::reading_time)
                        .label(Newsroom::PostReadingTime)
                        .numeric(0)
                        .suffix(Newsroom::MinutesAfter)
                        .placeholder(Newsroom::NotTimed),
                )),
            // Named apart from the activity log's card, which the View page shows under it.
            Section::new(Newsroom::PostDatesWordsComments)
                .lazy()
                .collapsible()
                .schema((
                    TextEntry::new(Post::created_at).label(Newsroom::PostCreated).since(),
                    TextEntry::new(Post::updated_at)
                        .label(Newsroom::PostUpdated)
                        .date_time(),
                    TextEntry::computed("word_count", word_count)
                        .label(Newsroom::PostWords)
                        .tooltip(Newsroom::PostWordsTooltip),
                    RepeatableEntry::relationship(Post::comments)
                        .label(Newsroom::PostComments)
                        .placeholder(Newsroom::NoComments)
                        .schema((
                            TextEntry::new(Comment::body).hidden_label().column_span_full(),
                            TextEntry::new(Comment::created_at)
                                .label(Newsroom::CommentWritten)
                                .since(),
                        ))
                        .column_span_full(),
                )),
        ))
    }

    /// The editors' working list. Its "Publishing" heading gathers whether, from when and until when
    /// a post is on the website. A viewer reads the list without acting on it.
    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextColumn::new(Post::id)
                    .label("ID")
                    .sortable()
                    .toggleable_hidden_by_default(),
                TextColumn::new(Post::title)
                    .label(Newsroom::PostTitle)
                    .description(Post::excerpt)
                    .weight(FontWeight::SemiBold)
                    .icon_with(|post: &Post| post.featured.then_some(Icon::Pin))
                    .sortable()
                    .searchable()
                    .card_title(),
                TextColumn::new(Post::slug)
                    .label(Newsroom::PostSlug)
                    .font_family(FontFamily::Mono)
                    .size(TextSize::ExtraSmall)
                    .toggleable_hidden_by_default(),
                TextColumn::new(Post::stage)
                    .label(Newsroom::PostStage)
                    .badge()
                    .labels(Stage::options())
                    .colors(Stage::colors())
                    .toggleable()
                    .card_badge(),
                TextColumn::relationship(Post::user, User::name)
                    .label(Newsroom::PostAuthor)
                    .url_to_related()
                    .sortable()
                    .searchable()
                    .card_meta(),
                // The desk files a post under a section from the list, searching the sections by name.
                // A contributor, whom an editor files, sees no section to choose.
                SelectColumn::relationship(Post::category_id, Category::name)
                    .label(Newsroom::PostCategory)
                    .placeholder(Newsroom::Uncategorized)
                    .searchable_options()
                    .visible_for(ability!(CategoryPolicy::view_any)),
            ))
            .column_group(ColumnGroup::new(
                Newsroom::PostPublishing,
                (
                    IconColumn::new(Post::published)
                        .label(Newsroom::PostPublished)
                        .boolean()
                        .alignment(Alignment::Center),
                    TextColumn::new(Post::published_at)
                        .label(Newsroom::PostPublishedAt)
                        .date_time()
                        .since_tooltip()
                        .sortable()
                        .card_meta(),
                    TextColumn::new(Post::expires_on)
                        .label(Newsroom::PostExpiresOn)
                        .date()
                        .toggleable_hidden_by_default(),
                    // Editors pin a post to the home page from the list as they plan the front page.
                    ToggleColumn::new(Post::featured)
                        .label(Newsroom::PostFeatured)
                        .on_icon(Icon::Pin)
                        .off_icon(Icon::PinOff)
                        .visible_for(ability!(PostPolicy::feature))
                        .toggleable_hidden_by_default(),
                ),
            ))
            .columns((
                // A writer corrects the counted reading time in the row, under the form's rules.
                TextInputColumn::new(Post::reading_time)
                    .label(Newsroom::PostReadingTime)
                    .suffix(Newsroom::Minutes)
                    .visible_from(ContainerSize::Xl3)
                    .toggleable_hidden_by_default(),
                TextColumn::new(Post::submitted_at)
                    .label(Newsroom::Submitted)
                    .since()
                    .sortable()
                    .toggleable_hidden_by_default(),
                // Staff writers' posts carry no fee, and show 0 ₫, written as the staff member's
                // language writes đồng. Admins budget the freelance fees of the posts a filter keeps,
                // and of each stage of the plan.
                TextColumn::new(Post::fee)
                    .label(Newsroom::PostFee)
                    .money("VND")
                    .default(0)
                    .summarize(Sum::new().label(Newsroom::Fees))
                    .visible_for(ability!(PostPolicy::view_fee))
                    .toggleable_hidden_by_default(),
                TextColumn::count(Post::comments)
                    .label(Newsroom::PostComments)
                    .numeric(0),
                // A post that draws abuse closes its comments from the list.
                CheckboxColumn::new(Post::comments_enabled)
                    .label(Newsroom::CommentsOpen)
                    .toggleable_hidden_by_default(),
                // Covers are landscape, as the website crops them.
                ImageColumn::new(Post::cover)
                    .label(Newsroom::PostCover)
                    .alt(Newsroom::PostCover)
                    .disk("local")
                    .image_width(48)
                    .image_height(32)
                    .toggleable_hidden_by_default(),
                TextColumn::new(Post::created_at)
                    .date_time()
                    .label(Newsroom::PostCreated)
                    .sortable()
                    .toggleable_hidden_by_default(),
            ))
            .filters((
                TernaryFilter::new(Post::published).label(Newsroom::PostPublished),
                TernaryFilter::new(Post::cover)
                    .label(Newsroom::PostCover)
                    .placeholder(Newsroom::WithOrWithoutCover)
                    .true_label(Newsroom::WithCover)
                    .false_label(Newsroom::WithoutCover),
                SelectFilter::new(Post::stage)
                    .label(Newsroom::PostStage)
                    .enum_options()
                    .multiple()
                    .placeholder(Newsroom::AnyStage),
                // Only writers sign posts, and the desk tells the freelancers from the staff writers.
                SelectFilter::relationship(Post::user, User::name)
                    .label(Newsroom::PostAuthor)
                    .query_with(|query, _user: &User| query.filter(User::role.is_in([Role::Author, Role::Contributor])))
                    .option_label_with(|writer: &User| match writer.role {
                        Role::Contributor => Newsroom::Freelance.message_with(&[("name", &writer.name)]),
                        _ => writer.name.clone(),
                    }),
                SelectFilter::relationship(Post::category, Category::name)
                    .label(Newsroom::PostCategory)
                    .preload()
                    .empty_option()
                    .empty_option_label(Newsroom::Uncategorized),
                QueryFilter::new("mine")
                    .label(Newsroom::MyPosts)
                    .toggle()
                    .query_with(|query: Builder<Post>, user: &User| query.filter(Post::user_id.eq(user.id))),
                // The desk finds the posts that have waited in review since before a day.
                DateFilter::new(Post::submitted_at).label(Newsroom::ReviewSubmitted),
                // The comments in the trash don't count as answers.
                TernaryFilter::query("has_comments")
                    .label(Newsroom::HasComments)
                    .query_with(|query: Builder<Post>, _user: &User, value| {
                        if value {
                            query.has_where(Post::comments, Comment::deleted_at.is_null())
                        } else {
                            query.doesnt_have_where(Post::comments, Comment::deleted_at.is_null())
                        }
                    }),
                QueryFilter::new("reading_time")
                    .label(Newsroom::PostReadingTime)
                    // Two narrow number fields fit side by side at every width, a filter's column included.
                    .schema(|form: Form<ReadingTime>| {
                        form.columns(Responsive::new(2)).components((
                            TextInput::new(ReadingTime::min)
                                .label(Newsroom::From)
                                .integer()
                                .min_value(1)
                                .suffix(Newsroom::Minutes)
                                .column_span(1),
                            TextInput::new(ReadingTime::max)
                                .label(Newsroom::To)
                                .integer()
                                .min_value(1)
                                .suffix(Newsroom::Minutes)
                                .column_span(1),
                        ))
                    })
                    .query_with(|query: Builder<Post>, _user: &User, input: &ReadingTime| {
                        query
                            .when_some(input.min, |query, min| query.filter(Post::reading_time.ge(min)))
                            .when_some(input.max, |query, max| query.filter(Post::reading_time.le(max)))
                    })
                    .indicators_with(|input: &ReadingTime| {
                        let mut chips = Vec::new();
                        if let Some(min) = input.min {
                            let reads = Newsroom::ReadsAtLeast.message_with(&[("minutes", &min)]);
                            chips.push(Indicator::new(reads).removing(ReadingTime::min));
                        }
                        if let Some(max) = input.max {
                            let reads = Newsroom::ReadsAtMost.message_with(&[("minutes", &max)]);
                            chips.push(Indicator::new(reads).removing(ReadingTime::max));
                        }
                        chips
                    }),
            ))
            // The editors' weekly plan: every stage's posts together, in the workflow's order, or every
            // section's, when the desk plans the website's front pages.
            .groups((
                halogen::table::Group::new(Post::stage)
                    .label(Newsroom::PostStage)
                    .labels(Stage::options())
                    .collapsible(),
                halogen::table::Group::relationship(Post::category, Category::name)
                    .label(Newsroom::PostSection)
                    .collapsible(),
            ))
            .default_sort_by([Sort::asc(Post::stage), Sort::desc(Post::published_at)])
            .search_placeholder(Newsroom::PostsSearch)
            // Editors combine several of the nine filters at once, in a modal wide enough for them that
            // keeps the weekly chart and the list above the fold: the six choices three to a row, and the
            // review's date, "Has comments" and the reading time's two fields on a row below. A phone
            // stacks them.
            .filters_layout(FiltersLayout::Modal)
            .filters_form_width(Width::FourExtraLarge)
            .filters_form_schema((
                FiltersGrid::new(
                    Responsive::new(1)
                        .from(ContainerSize::Sm, 2)
                        .from(ContainerSize::Xl3, 3)
                        .from(ContainerSize::Xl6, 6),
                )
                .filters(["published", "cover", "stage", "user", "category", "mine"]),
                FiltersGrid::new(Responsive::new(1).from(ContainerSize::Xl3, 3)).filters([
                    "submitted_at",
                    "has_comments",
                    "reading_time",
                ]),
            ))
            // An editor finds a post by a phrase of its text, its writer, its URL or its ID, the most
            // relevant first, among the archive's years of posts, or by the subject of a newsletter
            // issue that led with it.
            .searchable((
                Post::id,
                Post::slug,
                Post::excerpt,
                Post::content,
                (Post::issues, Issue::subject),
            ))
            .search_mode(SearchMode::FullText)
            .search_language("english_unaccent")
            .search_vector()
            .selectable()
            .column_manager_layout(ColumnManagerLayout::Modal)
            .column_manager_columns(2)
            .read_only_for(PostPolicy::read_only)
    }

    /// The whole shelf's list has the editors' queues in tabs, and offers the partners' feed while it
    /// has no posts. No tab matches a post published 90 days ago, and the feed adds new posts, so the
    /// archive's list has neither.
    fn configured_table(table: Table<Post>, shelf: &Shelf) -> Table<Post> {
        let table = Self::table(table);
        match shelf {
            Shelf::All => table
                .tabs([
                    Tab::new("all").label(Newsroom::PostsTabAll).icon(Icon::List),
                    // The editors' queue: posts in review that no editor took on yet.
                    Tab::new("needs_review")
                        .label(Newsroom::PostsTabNeedsReview)
                        .icon(Icon::ScanEye)
                        .filter(Post::stage, Stage::InReview)
                        .constraint(Post::reviewer_id, Is::Null)
                        .badge_count()
                        .badge_color(Color::Warning),
                    // A publication time still to come, which no column's value holds.
                    Tab::new("scheduled")
                        .label(Newsroom::PostsTabScheduled)
                        .icon(Icon::Clock)
                        .query_with(|query: Builder<Post>, _user: &User| {
                            query.filter(Post::published_at.gt(Timestamp::now()))
                        })
                        .badge_count(),
                ])
                .empty_state_action::<SyncPartnerFeed>(),
            Shelf::Archived => table,
        }
    }

    /// The list as a spreadsheet, for the editors' weekly planning and the syndication partners, who
    /// pick its columns in the export's dialog: what the list shows, its author and comment count
    /// among them, with each syndicated post's original URL and its tags.
    fn export(action: ExportAction<Post>) -> ExportAction<Post> {
        action.columns((
            ExportColumn::new(Post::canonical_url).label(Newsroom::OriginalUrl),
            ExportColumn::relationship(Post::tags, Tag::name)
                .label(Newsroom::PostTags)
                .separator("; "),
        ))
    }

    /// The partners' syndicated articles, from the spreadsheet their feeds export: each is filed by its
    /// original URL, which the form shows locked, so that importing the same feed again updates the
    /// articles rather than filing them twice. A partner's section that the magazine lacks files the
    /// article under News, and the partners write the day their licence ends day first.
    fn import(action: ImportAction<Post>) -> ImportAction<Post> {
        action
            .columns([
                ImportColumn::new(Post::title)
                    .required_mapping()
                    .example("Async traits land"),
                ImportColumn::new(Post::canonical_url)
                    .label("Original URL")
                    .required_mapping()
                    .example("https://partner.example/async-traits"),
                ImportColumn::new(Post::excerpt).example("What changes for libraries"),
                ImportColumn::relationship(Post::category_id, Category::name)
                    .label("Category")
                    .fallback("News")
                    .example("Rust"),
                ImportColumn::new(Post::expires_on)
                    .label("Licence ends")
                    .cast_with(day_first)
                    .example("31/12/2026"),
            ])
            .resolve_record(Post::canonical_url)
    }

    /// An editor publishes a post from its row, and a writer sends their draft to the editors from there.
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Publish>().add::<SubmitForReview>().group(
            ActionGroup::new()
                .group(
                    ActionGroup::new()
                        .label(Newsroom::Editorial)
                        .add::<Feature>()
                        .add::<ChangeAuthor>()
                        .add::<CopyCategoryToSelected>(),
                )
                .add_url(open_original())
                .add::<EditAction>()
                .add::<DeleteAction>(),
        )
    }

    /// The partners' articles come in from above the whole shelf's list, by their feed or by their
    /// spreadsheet, beside the way to the tags, which the sidebar leaves out: their list is where an
    /// editor deletes a tag and reads how many posts carry it. The archive takes no new posts.
    fn index_header_actions(actions: Actions<Self>, shelf: &Shelf) -> Actions<Self> {
        match shelf {
            Shelf::All => actions
                .add_resource_action::<SyncPartnerFeed>()
                .add_import()
                .add_resource_url(
                    ResourceUrlAction::new("Tags")
                        .label(Newsroom::PostTags)
                        .url_with(|_user: &User| ListUrl::<TagResource>::new().url())
                        .visible_for(ability!(PostTagPolicy::view_any)),
                ),
            Shelf::Archived => actions,
        }
    }

    /// The editor publishes, hands over and opens the original of the post they're reading or
    /// editing, as from its row, and previews it as the website will show it. The post's tabs lead
    /// to its View page.
    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        Self::post_header(actions).add::<DeleteAction>()
    }

    /// A moderator reading the post files a comment on it from here.
    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        Self::post_header(actions).add_url(add_comment()).add::<EditAction>()
    }

    /// The export sits with the selection's actions, as it exports what the list above it selects.
    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add_export().add::<PublishSelected>().add::<DeleteBulkAction>()
    }

    /// An editor asks an AI client to triage the review desk: it reads the posts, assigns the editor
    /// where the model's hooks allow it, and publishes the ready ones. Writers' fees never reach an AI
    /// client, even an admin's.
    fn ai() -> AiAccess<Self> {
        AiAccess::read()
            .description("The magazine's articles, from a writer's draft through review to publication.")
            .update()
            .action::<Publish>()
            .bulk_action::<PublishSelected>()
            .without_fields([Post::fee])
    }

    /// The newsroom's weekly digest script lists the week's published posts by category, and its
    /// search-engine script rewrites a post's SEO title, both without the writers' fees.
    fn api() -> ApiAccess<Self> {
        ApiAccess::read().update().without_fields([Post::fee])
    }

    /// The week's output sits above the list it counts; a post's own pages are about the post.
    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<PostsPerWeek>(|widget| widget.on(WidgetPage::Index))
    }

    /// A post's pages: the article, its editing, the readers' comments that the moderators work
    /// through, its tags, and how search engines list it.
    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages
            .view()
            .edit()
            .relation::<CommentsRelationManager>()
            .relation::<TagsRelationManager>()
            .page::<SeoPreviewPage>()
    }
}

/// The words of the post's content, without its markup.
fn word_count(post: &Post) -> usize {
    let content = post.content.as_deref().unwrap_or_default();
    let mut text = String::with_capacity(content.len());
    let mut in_tag = false;
    for char in content.chars() {
        match char {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                text.push(' ');
            }
            _ if !in_tag => text.push(char),
            _ => {}
        }
    }
    text.split_whitespace().count()
}

/// A partner's `31/12/2026`, day first, as the `2026-12-31` that a date field reads. Any other text is
/// left for the field to refuse.
fn day_first(cell: &str) -> Option<String> {
    match cell.split('/').collect::<Vec<_>>()[..] {
        [day, month, year] => Some(format!("{year}-{month:0>2}-{day:0>2}")),
        _ => Some(cell.to_owned()),
    }
}

/// Dates a post that the form publishes without a date: it goes out now.
fn publish_now(data: &mut FormData<Post>) {
    if data.get(Post::published) == Some(true) && data.get(Post::published_at) == Some(None) {
        data.insert(Post::published_at, Some(laravel::now().timestamp()));
    }
}

/// The minutes that the post's words take to read, at 200 a minute.
fn reading_time(post: &Post) -> i32 {
    i32::try_from(word_count(post).div_ceil(200)).unwrap_or(i32::MAX).max(1)
}

/// The children of the post's category, which its subcategory is one of, among the sections of the post's title.
pub async fn subcategories(category: i64) -> laravel::Result<impl IntoIterator<Item = (i64, String)>> {
    let children = Category::query()
        .filter(Category::publication_id.eq(halogen::tenancy::key::<Publication>()?))
        .filter(Category::parent_id.eq(category))
        .order_by(Category::name.asc())
        .get()
        .await?;
    Ok(children.into_iter().map(|child| (child.id, child.name)))
}

async fn unique_slug(post: &Post) -> laravel::Result<()> {
    let taken = Post::query()
        .filter(Post::publication_id.eq(post.publication_id))
        .filter(Post::slug.eq(post.slug.as_str()))
        .filter(Post::id.ne(post.id))
        .exists()
        .await?;
    if taken {
        return Err(laravel::abort_with(
            409,
            format!(
                "Another post already has the address \"{}\". Choose another title.",
                post.slug
            ),
        ));
    }
    Ok(())
}

/// Tells the staff member whom a new post names as its reviewer, once the post is saved.
#[listener]
pub async fn notify_reviewer_of_new_post(event: Event<RecordCreated>) -> laravel::Result<()> {
    match event.change("reviewer_id") {
        Some(change) if event.resource == "posts" => notify_reviewer(&change.new, &event.key, &event.actor).await,
        _ => Ok(()),
    }
}

/// Tells the staff member whom an edit chooses as the post's reviewer, once the post is saved.
#[listener]
pub async fn notify_reviewer_of_post(event: Event<RecordUpdated>) -> laravel::Result<()> {
    match event.change("reviewer_id") {
        Some(change) if event.resource == "posts" => notify_reviewer(&change.new, &event.key, &event.actor).await,
        _ => Ok(()),
    }
}

/// Notifies `reviewer`, unless they chose themselves.
async fn notify_reviewer(reviewer: &Value, key: &Value, actor: &Value) -> laravel::Result<()> {
    let (Some(reviewer), Some(key)) = (reviewer.as_i64(), key.as_i64()) else {
        return Ok(());
    };
    if actor.as_i64() == Some(reviewer) {
        return Ok(());
    }
    let (Some(reviewer), Some(post)) = (User::find(reviewer).await?, Post::find(key).await?) else {
        return Ok(());
    };
    // "Review now" opens Publish's modal on the post, on the list, once the list authorizes it.
    let review = NotificationAction::new("Review now")
        .url(PostResource::action_url::<Publish>(&post.id)?)
        .mark_as_read();
    // Queued, so that the reviewer hears of the review once the save commits.
    PostResource::open_the_post(Notification::new(Newsroom::YouReviewAPost), &post, [review])?
        .queue_to_database(&[reviewer])
        .await
}

impl PostResource {
    /// The most drafts a writer holds. A create past it halts with a toast.
    pub const MAX_DRAFTS: u64 = 20;

    /// The day The Forge first went out: no post, imported or not, was published before it.
    pub const FOUNDED_ON: civil::Date = civil::date(2019, 4, 1);

    /// The actions that the post's edit and View pages both show first.
    fn post_header(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<Publish>()
            .add::<ChangeAuthor>()
            .add_url(open_original())
            .add_url(preview_post())
    }

    /// `notification` about `post`, with its title and a link to its edit page, where its writer and
    /// its reviewer work on it, followed by the links of `more`.
    pub fn open_the_post(
        notification: Notification,
        post: &Post,
        more: impl IntoIterator<Item = NotificationAction>,
    ) -> laravel::Result<Notification> {
        let url = Self::url(ResourcePage::Edit(&post.id))?;
        let open = NotificationAction::new("Open the post")
            .label(Newsroom::OpenThePost)
            .url(url)
            .mark_as_read();
        Ok(notification
            .body(post.title.clone())
            .status(Status::Info)
            .icon(Icon::Newspaper)
            .actions(std::iter::once(open).chain(more)))
    }
}
