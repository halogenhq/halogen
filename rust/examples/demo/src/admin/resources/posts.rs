use std::time::Duration;

use halogen::action::{
    ActionGroup, Actions, BulkActions, DeleteAction, DeleteBulkAction, EditAction, ResourceUrlAction,
};
use halogen::ai::AiAccess;
use halogen::api::ApiAccess;
use halogen::entries::{IconEntry, ImageEntry, Infolist, RepeatableEntry, TextEntry};
use halogen::events::{RecordCreated, RecordUpdated};
use halogen::export::{ExportAction, ExportColumn};
use halogen::form::{
    AspectRatio, Checkbox, DatePicker, DateTimePicker, Derive, FileUpload, Flex, Form, FormActions, FormData, Grid,
    Group, Hidden, ImageDimensions, Operation, Radio, RichEditor, RichEditorNode, RichEditorTool, Section, Select,
    Slot, Text, TextInput, Textarea, ToggleButtons, ToolbarButtonGroup, ToolbarItem, field,
};
use halogen::i18n::Label;
use halogen::import::{ImportAction, ImportColumn};
use halogen::relation_manager::RelationManagers;
use halogen::rich_content::Mentions;
use halogen::schema::PageHeading;
use halogen::table::{
    Alignment, Board, CheckboxColumn, ColumnGroup, ContainerSize, DateFilter, FiltersGrid, FiltersLayout, FontFamily,
    FontWeight, IconColumn, IconSize, ImageColumn, Indicator, Is, QueryFilter, Responsive, SearchMode, SelectColumn,
    SelectFilter, Sort, Sum, Tab, Table, TernaryFilter, TextColumn, TextInputColumn, TextSize, ToggleColumn,
};
use halogen::widgets::{ListUrl, WidgetPage, Widgets};
use halogen::{
    Color, HasColor, HasDescription, HasIcon, HasOptions, Icon, Notification, NotificationAction, RecordLessPage,
    ResourceConfiguration, ResourcePage, Status, SubNavigation, Width, ability,
};
use laravel::auth::Access;
use laravel::db::Builder;
use laravel::event::{Event, listener};
use laravel::lang;
use laravel::time::{Dates, Timestamp, ToSpan, civil};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::admin::actions::{
    ChangeAuthor, CopyCategoryToSelected, Feature, Publish, PublishNow, PublishSelected, SubmitForReview,
    SyncPartnerFeed, add_comment, open_original, preview_post,
};
use crate::admin::blocks::MeetupCard;
use crate::admin::navigation::Desk;
use crate::admin::pages::SeoPreviewPage;
use crate::admin::relation_managers::{CommentsRelationManager, PostIssuesRelationManager, TagsRelationManager};
use crate::admin::resources::TagResource;
use crate::admin::widgets::PostsPerWeek;
use crate::jobs::ReindexPost;
use crate::models::{
    Category, CategoryPolicy, Comment, Issue, Post, PostPolicy, PostTagPolicy, Publication, Role, Stage, Tag, User,
    UserPolicy, Visibility,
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

/// The "Waiting for review" filter's form: whose review the posts wait for and for how long, by which the
/// desk finds what to remind a reviewer of or to hand to another.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ReviewWait {
    /// The reviewer: any, unless set.
    pub reviewer_id: Option<i64>,
    /// The fewest days since the post was submitted: any, unless set.
    pub days: Option<i32>,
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
            Self::Archived => Some("Archived posts".into()),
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
/// stops typing, so that a long piece is never lost to a closed tab, and an editor restores a headline
/// and a teaser from the post's timeline after a bad edit.
#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    model_label = "post",
    plural_model_label = "posts",
    navigation_label = "Posts",
    tenant = Publication,
    tenant_ownership_relationship = Post::publication_id,
    discussions,
    restorable,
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
        // The list colors each post's section.
        let query = query
            .with(Post::category)
            .when(user.role.is_writer(), |query| query.filter(Post::user_id.eq(user.id)));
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
            (RecordLessPage::Index, Shelf::All) => {
                Some(lang::get!("Every post of the title, from pitch to publication."))
            }
            (RecordLessPage::Index, Shelf::Archived) => Some(lang::get!(
                "Posts published more than 90 days ago, for corrections and search updates."
            )),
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
            .map_or_else(|| lang::get!("Uncategorized"), |category| category.name.clone());
        vec![("Author".into(), post.user.name.clone()), ("Category".into(), category)]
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
                lang::get!(
                    "You have :count drafts. Publish or delete one before starting another.",
                    count = drafts
                ),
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
                lang::get!("An editor changes a post once it's published."),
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
            lang::get!(":title is live: readers see this version now.", title = post.title)
        } else {
            post.title.clone()
        };
        let toast = Notification::new(lang::get!("Post saved"))
            .status(Status::Success)
            .body(body);
        Some(match Self::url(ResourcePage::View(&post.id)) {
            Ok(view) => toast.actions([NotificationAction::new("View").label("View").url(view)]),
            Err(_) => toast,
        })
    }

    /// A writer starts at the title and the article. What the desk files it under follows, and an aside
    /// keeps its stage and when it runs in view. The form lists its sections, so that the writer jumps
    /// to them on a phone.
    fn form(form: Form<Post>) -> Form<Post> {
        form.table_of_contents().components((
            // The policy sees a post as it was before the write, so it can't stop a writer from
            // naming someone else: a new post's author is the staff member who creates it. The edit
            // page shows whose post it is, and Change author hands it over.
            Hidden::fill_on_create(Post::user_id, |user: &User| user.id),
            // Side by side once the form has 48 rem: the aside's 320 px leave the writing column a readable
            // measure of about 66 characters, as on a desk's 1440 px screen beside the sidebar.
            Flex::new().from(ContainerSize::Xl3).schema((
                Group::new().schema((
                    Section::new("Content").schema((
                        TextInput::new(Post::title).required().max_length(255).autofocus(),
                        Textarea::new(Post::excerpt)
                            .rows(3)
                            .autosize()
                            .max_length(500)
                            .required_if(Post::stage, Stage::Ready)
                            .helper_text("The teaser under the headline, which a post needs before it's ready.")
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
                            .collaborative()
                            .disabled_when(field(Post::stage).eq("ready"))
                            .hint("Locked while the post is Ready.")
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
                                        "Heading",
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
                            // The Media library keeps an article's images for another one.
                            .without_deleting_files_with_record()
                            .column_span_full(),
                        // Covers are licensed: the `local` disk is private, and the previews use signed URLs that
                        // expire. The website's cover slot is 16:9 and 640 pixels wide.
                        FileUpload::new(Post::cover)
                            .image()
                            .disk("local")
                            .directory("covers")
                            .accepted_file_types(["image/jpeg", "image/png", "image/webp"])
                            .max_size(2_048)
                            .image_aspect_ratio(AspectRatio::new(16, 9))
                            .image_dimensions(ImageDimensions::new().min_width(640))
                            .column_span_full(),
                        Checkbox::new(Post::cover_licensed)
                            .label("Licensed cover")
                            .helper_text("The magazine holds the rights to this cover.")
                            .accepted()
                            .visible_when(field(Post::cover).filled()),
                    )),
                    Section::new("Details").columns(2).schema((
                        Select::relationship(Post::user_id, User::name)
                            .label("Author")
                            .hidden_on(Operation::Create)
                            .read_only(),
                        // An editor tags a post with a topic the magazine hasn't covered yet without leaving it.
                        Select::belongs_to_many(Post::tags, Tag::name)
                            .label("Tags")
                            .create_option_form(),
                        // An editor files a contributor's post: they see its category but list none to choose.
                        Select::relationship(Post::category_id, Category::name)
                            .label("Category")
                            .editable_for(ability!(CategoryPolicy::view_any)),
                        Select::new(Post::subcategory_id)
                            .label("Subcategory")
                            .options_with(Post::category_id, subcategories)
                            .editable_for(ability!(CategoryPolicy::view_any)),
                        // Writers see the reviewer an editor chose but can't change it. Only verified staff
                        // review, found by name or email, and the editor tells them apart by their portraits.
                        Select::relationship(Post::reviewer_id, User::name)
                            .label("Reviewer")
                            .editable_for(ability!(PostPolicy::assign_reviewer))
                            .query_with(|query, _user: &User| query.filter(User::email_verified_at.is_not_null()))
                            .searchable_columns([User::name, User::email])
                            .option_label_with(|reviewer: &User| format!("{} ({})", reviewer.name, reviewer.email))
                            .option_image_with(User::avatar_url)
                            .visible_when(field(Post::stage).is_in(["in_review", "ready"])),
                        TextInput::new(Post::reading_time)
                            .min_value(1)
                            .max_value(600)
                            .suffix("min"),
                        // Đồng, read and grouped as the staff member's language writes them.
                        TextInput::new(Post::fee)
                            .money("VND")
                            .min_value(0)
                            .helper_text("What the magazine pays a freelance writer.")
                            .visible_for(ability!(PostPolicy::view_fee)),
                        Grid::new().columns(Responsive::new(2)).column_span_full().schema((
                            TextEntry::new(Post::created_at)
                                .label("Created")
                                .date_time()
                                .hidden_on(Operation::Create),
                            TextEntry::computed("word_count", word_count)
                                .label("Words")
                                .hidden_on(Operation::Create),
                        )),
                    )),
                )),
                Group::new().without_grow().schema((
                    // A contributor sees whether and when the post is out, and an editor publishes it, at
                    // once from the section's header.
                    Section::new("Publishing")
                        .icon(Icon::Send)
                        .collapsible()
                        .header_actions(FormActions::new().add::<PublishNow>())
                        .schema((
                            // Two to a line in the aside, in the order that a post goes through them.
                            ToggleButtons::new(Post::stage)
                                .options(Stage::options())
                                .colors(Stage::colors())
                                .icons(Stage::icons())
                                .default(Stage::Draft)
                                .columns(Responsive::new(2)),
                            Checkbox::new(Post::published).editable_for(ability!(PostPolicy::publish_posts)),
                            DateTimePicker::new(Post::published_at)
                                .min_date(Self::FOUNDED_ON)
                                .visible_when(field(Post::published).is_true())
                                .editable_for(ability!(PostPolicy::publish_posts)),
                            DatePicker::new(Post::expires_on).helper_text("The last day the post is shown."),
                            Radio::new(Post::visibility)
                                .enum_options()
                                .descriptions(Visibility::descriptions())
                                .default(Visibility::Public)
                                .inline(),
                            Checkbox::new(Post::comments_enabled).default(true).label("Comments"),
                            Checkbox::new(Post::featured)
                                .helper_text("Pin the post to the top of the home page.")
                                .visible_for(ability!(PostPolicy::feature)),
                        )),
                    Section::new("Search engines").icon(Icon::Search).collapsed().schema((
                        TextInput::new(Post::seo_title)
                            .label("SEO title")
                            .derive_from(Post::title, Derive::Copy)
                            .max_length(255)
                            .helper_text("Follows the title until edited."),
                        TextInput::new(Post::canonical_url)
                            .label("Canonical URL")
                            .url()
                            .disabled()
                            .hint(Text::markdown("Set on **import**"))
                            .hint_color(Color::Info)
                            .hint_icon(Icon::Lock)
                            .hint_icon_tooltip(
                                "An imported post points search engines at the address where it first ran.",
                            ),
                    )),
                )),
            )),
        ))
    }

    /// The View page shows the post rather than its form: the article in the main column, and beside it
    /// where the post stands, who wrote it and how search engines see it. On a phone, where it stands
    /// comes first. The comments load once their section shows.
    fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
        infolist.components((Flex::new().from(ContainerSize::Xl3).schema((
            Group::new().schema((
                Section::new("Article").schema((
                    TextEntry::new(Post::excerpt)
                        .line_clamp(3)
                        .placeholder("No excerpt yet")
                        .column_span_full(),
                    // The server sanitizes the article with the rich editor's allow-list, so a `<script>` that
                    // reached the database never runs on the page.
                    // The editor stores the article's images on the private `local` disk, so each shows by a
                    // signed URL.
                    TextEntry::new(Post::content)
                        .html()
                        .custom_block::<MeetupCard>()
                        .file_attachments_disk("local")
                        .label("Article")
                        .hidden_label()
                        .placeholder("Not written yet")
                        .column_span_full(),
                    // The `local` disk is private: the cover shows by a signed URL that expires, and a cover
                    // that a storage cleanup removed shows as no cover.
                    ImageEntry::new(Post::cover)
                        .alt("Cover")
                        .disk("local")
                        .check_file_existence()
                        .placeholder("No cover")
                        .column_span_full(),
                )),
                Section::new("Comments")
                    .lazy()
                    .schema((RepeatableEntry::relationship(Post::comments)
                        .label("Comments")
                        .hidden_label()
                        .placeholder("No comments yet")
                        .columns(Responsive::new(1).from(ContainerSize::Md, 4))
                        .schema((
                            TextEntry::new(Comment::body).hidden_label().column_span(3),
                            TextEntry::new(Comment::created_at)
                                .label("Written")
                                .hidden_label()
                                .since()
                                .size(TextSize::ExtraSmall)
                                .color(Color::Gray)
                                .alignment(Alignment::End),
                        ))
                        .column_span_full(),)),
            )),
            Group::new().without_grow().schema((
                Section::new("Publishing")
                    .columns(Responsive::new(2).from(ContainerSize::Lg, 3))
                    .column_order(-1)
                    .schema((
                        TextEntry::new(Post::stage)
                            .badge()
                            .labels(Stage::options())
                            .colors(Stage::colors())
                            .icons(Stage::icons()),
                        // The lock or the globe beside Private or Public.
                        IconEntry::new(Post::visibility)
                            .icons(Visibility::icons())
                            .colors(Visibility::colors())
                            .labels(Visibility::options())
                            .size(IconSize::Small),
                        IconEntry::new(Post::published).boolean().size(IconSize::Small),
                        TextEntry::new(Post::published_at)
                            .since()
                            .date_time_tooltip()
                            .placeholder("Not published"),
                        TextEntry::new(Post::expires_on).date().placeholder("No expiry"),
                        // Only the admins who pay the writers see what a post earns, and the others never receive it.
                        TextEntry::new(Post::fee)
                            .money("VND")
                            .locale("vi-VN")
                            .placeholder("No fee")
                            .visible_for(ability!(PostPolicy::view_fee)),
                    )),
                Section::new("Details").columns(Responsive::new(2)).schema((
                    TextEntry::relationship(Post::user, User::name)
                        .label("Author")
                        .avatar()
                        .suffix_action::<ChangeAuthor>()
                        .column_span_full(),
                    TextEntry::relationship(Post::tags, Tag::handle)
                        .label("Tags")
                        .badge()
                        .prefix("#")
                        .limit_list(5)
                        .expandable_limited_list()
                        .placeholder("No tags")
                        .column_span_full(),
                    TextEntry::new(Post::reading_time)
                        .numeric(0)
                        .suffix(" min")
                        .placeholder("Not timed"),
                    TextEntry::computed("word_count", word_count)
                        .label("Words")
                        .tooltip("Counted from the content"),
                    TextEntry::new(Post::created_at).label("Created").since(),
                    TextEntry::new(Post::updated_at).label("Updated").date_time(),
                )),
                Section::new("Search engines").schema((
                    TextEntry::new(Post::seo_title)
                        .label("SEO title")
                        .limit(60)
                        .placeholder("The title")
                        .column_span_full(),
                    TextEntry::new(Post::slug)
                        .font_family(FontFamily::Mono)
                        .copyable()
                        .column_span_full(),
                    TextEntry::new(Post::canonical_url)
                        .label("Canonical URL")
                        .placeholder("Written here")
                        .copyable()
                        .suffix_url_action(open_original())
                        .column_span_full(),
                )),
            )),
        )),))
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
                    .description(Post::excerpt)
                    .weight(FontWeight::SemiBold)
                    .icon_with(|post: &Post| post.featured.then_some(Icon::Pin))
                    .sortable()
                    .searchable()
                    .card_title(),
                TextColumn::new(Post::slug)
                    .font_family(FontFamily::Mono)
                    .size(TextSize::ExtraSmall)
                    .toggleable_hidden_by_default(),
                TextColumn::new(Post::stage)
                    .badge()
                    .labels(Stage::options())
                    .colors(Stage::colors())
                    .icon_with(|post: &Post| Some(post.stage.icon()))
                    .toggleable()
                    .card_badge(),
                TextColumn::relationship(Post::user, User::name)
                    .label("Author")
                    .avatar()
                    .url_to_related()
                    .sortable()
                    .searchable()
                    .card_meta(),
                // The desk files a post under a section from the list, searching the sections by name.
                // A contributor, whom an editor files, sees no section to choose.
                SelectColumn::relationship(Post::category_id, Category::name)
                    .label("Category")
                    .placeholder("Uncategorized")
                    .searchable_options()
                    .color_with(|post: &Post| post.category.as_ref().and_then(Category::swatch))
                    .visible_for(ability!(CategoryPolicy::view_any))
                    .card_meta(),
            ))
            .column_group(ColumnGroup::new(
                "Publishing",
                (
                    IconColumn::new(Post::published).boolean().alignment(Alignment::Center),
                    TextColumn::new(Post::published_at)
                        .date_time()
                        .since_tooltip()
                        .sortable()
                        .card_meta(),
                    TextColumn::new(Post::expires_on).date().toggleable_hidden_by_default(),
                    // Editors pin a post to the home page from the list as they plan the front page.
                    ToggleColumn::new(Post::featured)
                        .on_icon(Icon::Pin)
                        .off_icon(Icon::PinOff)
                        .visible_for(ability!(PostPolicy::feature))
                        .toggleable_hidden_by_default(),
                ),
            ))
            .columns((
                // A writer corrects the counted reading time in the row, under the form's rules.
                TextInputColumn::new(Post::reading_time)
                    .suffix("min")
                    .visible_from(ContainerSize::Xl3)
                    .toggleable_hidden_by_default(),
                TextColumn::new(Post::submitted_at)
                    .label("Submitted")
                    .since()
                    .sortable()
                    .toggleable_hidden_by_default(),
                // Staff writers' posts carry no fee, and show 0 ₫, written as the staff member's
                // language writes đồng. Admins budget the freelance fees of the posts a filter keeps,
                // and of each stage of the plan.
                TextColumn::new(Post::fee)
                    .money("VND")
                    .default(0)
                    .summarize(Sum::new().label("Fees"))
                    .visible_for(ability!(PostPolicy::view_fee))
                    .toggleable_hidden_by_default(),
                TextColumn::count(Post::comments).label("Comments").numeric(0),
                // A post that draws abuse closes its comments from the list.
                CheckboxColumn::new(Post::comments_enabled)
                    .label("Comments open")
                    .toggleable_hidden_by_default(),
                // Covers are landscape, as the website crops them.
                ImageColumn::new(Post::cover)
                    .alt("Cover")
                    .disk("local")
                    .image_width(48)
                    .image_height(32)
                    .toggleable_hidden_by_default(),
                TextColumn::new(Post::created_at)
                    .date_time()
                    .label("Created")
                    .sortable()
                    .toggleable_hidden_by_default(),
            ))
            .filters((
                TernaryFilter::new(Post::published),
                TernaryFilter::new(Post::cover)
                    .placeholder("With or without a cover")
                    .true_label("With a cover")
                    .false_label("Without a cover"),
                SelectFilter::new(Post::stage)
                    .enum_options()
                    .multiple()
                    .placeholder("Any stage")
                    .promoted(),
                // Only writers sign posts, and the desk tells the freelancers from the staff writers.
                SelectFilter::relationship(Post::user, User::name)
                    .label("Author")
                    .query_with(|query, _user: &User| query.filter(User::role.is_in([Role::Author, Role::Contributor])))
                    .option_label_with(|writer: &User| match writer.role {
                        Role::Contributor => lang::get!(":name (freelance)", name = writer.name),
                        _ => writer.name.clone(),
                    }),
                SelectFilter::relationship(Post::category, Category::name)
                    .label("Category")
                    .preload()
                    .empty_option()
                    .empty_option_label("Uncategorized"),
                QueryFilter::new("mine")
                    .label("My posts")
                    .toggle()
                    .promoted()
                    .query_with(|query: Builder<Post>, user: &User| query.filter(Post::user_id.eq(user.id))),
                // The desk finds the posts that have waited in review since before a day.
                DateFilter::new(Post::submitted_at).label("Submitted for review"),
                // The comments in the trash don't count as answers.
                TernaryFilter::query("has_comments").label("Has comments").query_with(
                    |query: Builder<Post>, _user: &User, value| {
                        if value {
                            query.has_where(Post::comments, Comment::deleted_at.is_null())
                        } else {
                            query.doesnt_have_where(Post::comments, Comment::deleted_at.is_null())
                        }
                    },
                ),
                QueryFilter::new("reading_time")
                    .label("Reading time")
                    // Two narrow number fields fit side by side at every width, a filter's column included.
                    .schema(|form: Form<ReadingTime>| {
                        form.columns(Responsive::new(2)).components((
                            TextInput::new(ReadingTime::min)
                                .label("From")
                                .integer()
                                .min_value(1)
                                .suffix("min")
                                .column_span(1),
                            TextInput::new(ReadingTime::max)
                                .label("To")
                                .integer()
                                .min_value(1)
                                .suffix("min")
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
                            let reads = lang::get!("Reads in :minutes min or more", minutes = min);
                            chips.push(Indicator::new(reads).removing(ReadingTime::min));
                        }
                        if let Some(max) = input.max {
                            let reads = lang::get!("Reads in :minutes min or less", minutes = max);
                            chips.push(Indicator::new(reads).removing(ReadingTime::max));
                        }
                        chips
                    }),
                QueryFilter::new("review")
                    .label("Waiting for review")
                    // Only verified staff review, found by name or email, as the post's form offers them. Moderators
                    // have no staff list to choose from.
                    .schema(|form: Form<ReviewWait>| {
                        form.columns(Responsive::new(2)).components((
                            Select::relationship(ReviewWait::reviewer_id, User::name)
                                .label("Reviewer")
                                .visible_for(ability!(UserPolicy::view_any))
                                .query_with(|query, _user: &User| query.filter(User::email_verified_at.is_not_null()))
                                .searchable_columns([User::name, User::email])
                                .column_span(1),
                            TextInput::new(ReviewWait::days)
                                .label("For at least")
                                .integer()
                                .min_value(1)
                                .max_value(365)
                                .suffix("days")
                                .column_span(1),
                        ))
                    })
                    .query_with(|query: Builder<Post>, _user: &User, input: &ReviewWait| {
                        query
                            .filter(Post::stage.eq(Stage::InReview))
                            .when_some(input.reviewer_id, |query, reviewer| {
                                query.filter(Post::reviewer_id.eq(reviewer))
                            })
                            .when_some(input.days, |query, days| {
                                query.filter(Post::submitted_at.le(Timestamp::now().minus(days.days())))
                            })
                    }),
            ))
            // The editors' weekly plan: every stage's posts together, in the workflow's order, or every
            // section's, when the desk plans the website's front pages: it opens the ones it works on.
            .groups((
                halogen::table::Group::new(Post::stage)
                    .labels(Stage::options())
                    .collapsible(),
                halogen::table::Group::relationship(Post::category, Category::name)
                    .label("Section")
                    .collapsed(),
            ))
            // The desk's planning meeting moves the posts from an idea to ready, and a writer hands their
            // own draft to it.
            .board(
                Board::new(Post::stage)
                    .colors(Stage::colors())
                    .icons(Stage::icons())
                    .can_move_with(|post: &Post, _from, to, user: &User| may_move(user, post, to)),
            )
            .default_sort_by([Sort::asc(Post::stage), Sort::desc(Post::published_at)])
            .search_placeholder("Search text, author, slug or ID")
            // Editors combine several of the ten filters at once, in a modal wide enough for them that
            // keeps the weekly chart and the list above the fold: the six choices three to a row, and the
            // others two to a row below, where the two forms have the room for their fields. A phone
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
                FiltersGrid::new(Responsive::new(1).from(ContainerSize::Xl3, 2)).filters([
                    "submitted_at",
                    "has_comments",
                    "reading_time",
                    "review",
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
                    Tab::new("all").label("All").icon(Icon::List).badge_count(),
                    // The editors' queue: posts in review that no editor took on yet.
                    Tab::new("needs_review")
                        .label("No reviewer")
                        .icon(Icon::ScanEye)
                        .filter(Post::stage, Stage::InReview)
                        .constraint(Post::reviewer_id, Is::Null)
                        .badge_count()
                        .badge_color(Color::Warning),
                    // A publication time still to come, which no column's value holds.
                    Tab::new("scheduled")
                        .label("Scheduled")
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
            ExportColumn::new(Post::canonical_url).label("Original URL"),
            ExportColumn::relationship(Post::tags, Tag::name)
                .label("Tags")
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
                    .guess(["Original URL"])
                    .required_mapping()
                    .example("https://partner.example/async-traits"),
                ImportColumn::new(Post::excerpt).example("What changes for libraries"),
                ImportColumn::relationship(Post::category_id, Category::name)
                    .label("Category")
                    .guess(["Category"])
                    .fallback("News")
                    .example("Rust"),
                ImportColumn::new(Post::expires_on)
                    .label("Licence ends")
                    .guess(["Licence ends"])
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
                        .label("Editorial")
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
                        .label("Tags")
                        .url_with(|_user: &User| ListUrl::<TagResource>::new().url())
                        .visible_for(ability!(PostTagPolicy::view_any)),
                ),
            Shelf::Archived => actions,
        }
    }

    /// The editor publishes, hands over and opens the original of the post they're reading or
    /// editing, as from its row, and previews it as the website will show it. The post's tabs lead
    /// to its other pages.
    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        Self::post_header(actions).add::<DeleteAction>()
    }

    /// A moderator reading the post files a comment on it from here.
    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        Self::post_header(actions).add_url(add_comment())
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
            .action_with::<Publish>(|tool| {
                tool.description(
                    "Publishes the post for readers: now, or at `published_at` when the editor gives a time.",
                )
            })
            .bulk_action::<PublishSelected>()
            .relation_manager::<TagsRelationManager>()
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

    /// The newsletter's issues that lead with the post, under its form and its article.
    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<PostIssuesRelationManager>()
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

/// Whether `user` may move `post` to another stage on the board: an editor to any, once a ready post
/// has the excerpt that the form asks for, and a writer their draft to review.
fn may_move(user: &User, post: &Post, to: Stage) -> Access {
    let ready = to == Stage::Ready;
    if user.role.is_writer() {
        return if ready {
            Access::deny(lang::get!("The editors review a post before it's ready."))
        } else {
            SubmitForReview::access(user, post)
        };
    }
    if ready && post.excerpt.as_deref().is_none_or(|excerpt| excerpt.trim().is_empty()) {
        return Access::deny(lang::get!("A ready post needs an excerpt."));
    }
    Access::allow()
}

/// The website addresses a post by its slug, so another post of its title never has it.
pub(crate) async fn unique_slug(post: &Post) -> laravel::Result<()> {
    let taken = Post::query()
        .filter(Post::publication_id.eq(post.publication_id))
        .filter(Post::slug.eq(post.slug.as_str()))
        .filter(Post::id.ne(post.id))
        .exists()
        .await?;
    if taken {
        return Err(laravel::abort_with(
            409,
            lang::get!(
                "Another post already has the address \":slug\". Choose another title.",
                slug = post.slug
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
        .label("Review now")
        .url(PostResource::action_url::<Publish>(&post.id)?)
        .mark_as_read();
    // Queued, so that the reviewer hears of the review once the save commits.
    PostResource::open_the_post(Notification::new("You review a post"), &post, [review])?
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
            .label("Open the post")
            .url(url)
            .mark_as_read();
        Ok(notification
            .body(post.title.clone())
            .status(Status::Info)
            .icon(Icon::Newspaper)
            .actions(std::iter::once(open).chain(more)))
    }
}
