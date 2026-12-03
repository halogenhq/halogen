use halogen::action::{ActionGroup, Actions, BulkActions, DeleteAction, DeleteBulkAction, EditAction};
use halogen::entries::{IconEntry, ImageEntry, Infolist, RepeatableEntry, TextEntry};
use halogen::form::{
    Breakpoints, Checkbox, DateTimePicker, FileUpload, Form, Grid, Hidden, Operation, Radio, Section, Select,
    TextInput, Textarea, Toggle, field,
};
use halogen::relation_manager::RelationManagers;
use halogen::table::{
    Breakpoint, FilterValue, FiltersLayout, IconColumn, ImageColumn, QueryFilter, SelectFilter, Table, TernaryFilter,
    TextColumn,
};
use halogen::{Badge, Color, Icon};
use laravel::db::Builder;
use laravel::validation::{Rule, Rules};

use crate::admin::actions::{ChangeAuthor, Publish, PublishSelected, open_original};
use crate::admin::relation_managers::TagsRelationManager;
use crate::jobs::NotePostSaved;
use crate::models::{Category, Comment, Post, PostPolicy, Tag, User};

/// The most drafts one user may hold. A create past it halts with a toast.
pub const MAX_DRAFTS: u64 = 20;

pub const STATUSES: [(&str, &str); 3] = [("draft", "Draft"), ("review", "In review"), ("published", "Published")];

#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    view = true,
    navigation_icon = Icon::Newspaper,
    navigation_group = "Content",
    navigation_sort = 1,
    record_title_attribute = "title"
)]
impl PostResource {
    /// The drafts that the user may see, which the sidebar counts after the page loads.
    async fn navigation_badge(user: &User) -> laravel::Result<Option<Badge>> {
        let drafts = Self::query(Post::query(), user)
            .filter(Post::published.eq(false))
            .count()
            .await?;
        Ok((drafts > 0).then(|| Badge::new(drafts).color(Color::Warning)))
    }

    /// Authors reach only their own posts: anyone else's is a 404 to them.
    fn query(query: Builder<Post>, user: &User) -> Builder<Post> {
        query.when(user.is_author(), |query| query.filter(Post::user_id.eq(user.id)))
    }

    /// The "My posts" toggle: the posts the user wrote.
    #[filter("mine")]
    fn mine(query: Builder<Post>, user: &User, _value: &FilterValue) -> Builder<Post> {
        query.filter(Post::user_id.eq(user.id))
    }

    async fn before_create(user: &User) -> laravel::Result<()> {
        let drafts = Post::query()
            .filter(Post::user_id.eq(user.id))
            .filter(Post::published.eq(false))
            .count()
            .await?;
        if drafts >= MAX_DRAFTS {
            return Err(laravel::abort_with(
                409,
                format!("You have {drafts} drafts. Publish or delete one before starting another."),
            ));
        }
        Ok(())
    }

    async fn after_create(post: &Post, _user: &User) -> laravel::Result<()> {
        unique_slug(post).await
    }

    fn before_save(post: &Post, user: &User) -> laravel::Result<()> {
        if user.is_author() && post.published {
            return Err(laravel::abort_with(
                409,
                "An editor changes a post once it's published.",
            ));
        }
        Ok(())
    }

    /// The model's hooks derive the slug from the title as they write, so only the saved post
    /// tells whether it's taken. The panel's transaction rolls the write back when it is, and
    /// with it the audit log's entry and the job that a save starts.
    async fn after_save(post: &Post, _user: &User) -> laravel::Result<()> {
        unique_slug(post).await?;
        NotePostSaved { post_id: post.id }.dispatch().await?;
        Ok(())
    }

    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            Select::relationship(Post::user_id, User::name)
                .label("Author")
                .required()
                .hidden_on(Operation::Edit),
            // Authors reach only their own user, so they can choose only themselves, but keep a
            // reviewer that an editor chose. Only verified users review, found by name or email.
            Select::relationship(Post::reviewer_id, User::name)
                .label("Reviewer")
                .editable_by(PostPolicy::assign_reviewer)
                .modify_query(|query, _user: &User| query.filter(User::email_verified_at.is_not_null()))
                .searchable_columns([User::name, User::email])
                .option_label(|reviewer: &User| format!("{} ({})", reviewer.name, reviewer.email)),
            TextInput::new(Post::title).required().max_length(255),
            Grid::new()
                .columns(Breakpoints {
                    md: Some(2),
                    ..Breakpoints::default()
                })
                .schema((
                    Select::new(Post::status).options(STATUSES).default("draft"),
                    Select::belongs_to_many(Post::tags, Tag::name),
                )),
            Textarea::new(Post::body)
                .max_length(5_000)
                .rows(6)
                .autosize()
                .column_span_full(),
            Section::new("Publishing")
                .description("When readers see the post.")
                .collapsible()
                .schema((
                    Toggle::new(Post::published)
                        .on_icon(Icon::Eye)
                        .off_icon(Icon::EyeOff)
                        .on_color(Color::Success),
                    DateTimePicker::new(Post::published_at).visible_when(field(Post::published).is_true()),
                )),
            DateTimePicker::new(Post::expires_on).helper_text("The last day the post is shown."),
            TextInput::new(Post::reading_time)
                .min_value(1)
                .max_value(600)
                .suffix("min")
                .helper_text("In minutes."),
            Checkbox::new(Post::featured)
                .helper_text("Pin the post to the top of the home page.")
                .visible_to(PostPolicy::feature),
            Radio::new(Post::visibility)
                .options([
                    ("public", "Public"),
                    ("members", "Members only"),
                    ("private", "Private"),
                ])
                .descriptions([("members", "Readers who are signed in."), ("private", "Only you.")])
                .default("public")
                .inline(),
            Radio::new(Post::comments_enabled)
                .boolean()
                .default(true)
                .label("Comments"),
            Checkbox::new(Post::sponsored)
                .declined()
                .helper_text("The blog doesn't take sponsored posts.")
                .hidden_on(Operation::Edit),
            halogen::form::DatePicker::new(Post::starts_on).min_date(laravel::time::civil::date(2020, 1, 1)),
            // Where the post comes from: the panel, or an import, whose address the edit page shows.
            Grid::new().columns(1).schema((
                Hidden::new(Post::source).default("panel"),
                TextInput::new(Post::canonical_url)
                    .label("Canonical URL")
                    .url()
                    .disabled()
                    .hint("Set on import")
                    .hint_icon(Icon::Lock)
                    .hidden_on(Operation::Create),
            )),
            TextEntry::new(Post::created_at)
                .label("Created")
                .hidden_on(Operation::Create),
            TextEntry::state("word_count", |post: &Post| {
                post.body.as_deref().unwrap_or_default().split_whitespace().count()
            })
            .label("Words")
            .hidden_on(Operation::Create),
        ))
        .components((
            Grid::new()
                .columns(Breakpoints {
                    md: Some(2),
                    ..Breakpoints::default()
                })
                .schema((
                    Select::relationship(Post::category_id, Category::name).label("Category"),
                    Select::new(Post::subcategory_id)
                        .label("Subcategory")
                        .options_from(Post::category_id, subcategories),
                )),
            // The `local` disk is private: the previews use signed URLs that expire.
            FileUpload::new(Post::cover)
                .image()
                .disk("local")
                .directory("covers")
                .max_size_kb(2_048)
                .column_span_full(),
        ))
    }

    /// The View page shows the post rather than its form: its author and tags through their
    /// relations, its status as a badge and its dates in the reader's time zone. Its activity, counted
    /// from the body, and its comments load once their section shows.
    fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
        infolist.components((
            TextEntry::new(Post::title).column_span_full(),
            TextEntry::relationship(Post::user, User::name).label("Author"),
            TextEntry::new(Post::status)
                .badge()
                .labels(STATUSES)
                .colors([("review", Color::Warning), ("published", Color::Success)]),
            TextEntry::relationship(Post::tags, Tag::name)
                .label("Tags")
                .badge()
                .placeholder("No tags"),
            IconEntry::new(Post::published).boolean(),
            TextEntry::new(Post::canonical_url)
                .label("Canonical URL")
                .placeholder("Written here")
                .url(|post: &Post| post.canonical_url.clone())
                .open_url_in_new_tab()
                .copyable(),
            TextEntry::new(Post::body).placeholder("No body yet").column_span_full(),
            // The `local` disk is private: the cover shows by a signed URL that expires.
            ImageEntry::new(Post::cover)
                .alt("Cover")
                .disk("local")
                .placeholder("No cover")
                .column_span_full(),
            Section::new("Publishing").schema((
                TextEntry::new(Post::published_at)
                    .date_time()
                    .placeholder("Not published"),
                TextEntry::new(Post::expires_on).date().placeholder("Never"),
                TextEntry::new(Post::reading_time)
                    .numeric(0)
                    .suffix(" min")
                    .placeholder("Not timed"),
            )),
            Section::new("Activity").lazy().collapsible().schema((
                TextEntry::new(Post::created_at).label("Created").since(),
                TextEntry::new(Post::updated_at).label("Updated").date_time(),
                TextEntry::state("word_count", |post: &Post| {
                    post.body.as_deref().unwrap_or_default().split_whitespace().count()
                })
                .label("Words")
                .tooltip("Counted from the body"),
                RepeatableEntry::relationship(Post::comments)
                    .label("Comments")
                    .placeholder("No comments yet")
                    .schema((
                        TextEntry::new(Comment::body).hidden_label().column_span_full(),
                        TextEntry::new(Comment::created_at).label("Written").since(),
                    ))
                    .column_span_full(),
            )),
        ))
    }

    /// The policy sees a post as it was before the write, so it can't stop a user from writing
    /// someone else's id: a new post's author must be the user who creates it, and the author of
    /// an existing post can't be changed.
    fn rules(user: &User, _record: Option<&Post>) -> Rules {
        Rules::new().field("user_id", [Rule::one_of([user.id.to_string()])])
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextColumn::new(Post::id).label("ID").sortable().toggleable(),
                TextColumn::new(Post::title)
                    .description(Post::canonical_url)
                    .sortable()
                    .searchable(),
                TextColumn::new(Post::slug).toggleable(),
                IconColumn::new(Post::published).boolean(),
                TextColumn::new(Post::published_at).date_time(),
                TextColumn::new(Post::created_at)
                    .date_time()
                    .label("Created")
                    .sortable()
                    .toggleable(),
            ))
            .columns((
                TextColumn::new(Post::status).badge().labels(STATUSES).toggleable(),
                TextColumn::new(Post::reading_time)
                    .numeric(0)
                    .suffix(" min")
                    .visible_from(Breakpoint::Md)
                    .toggleable_hidden_by_default(),
                TextColumn::new(Post::cost)
                    .money("USD")
                    .placeholder("Not costed")
                    .visible_when(PostPolicy::view_cost),
            ))
            .columns((
                TextColumn::relationship(Post::user, User::name)
                    .label("Author")
                    .sortable()
                    .searchable(),
                TextColumn::count(Post::comments).label("Comments").numeric(0),
                ImageColumn::new(Post::cover).alt("Cover").disk("local").size(32),
            ))
            .filters((
                TernaryFilter::new(Post::published),
                TernaryFilter::new(Post::published_at).name("scheduled"),
                SelectFilter::relationship(Post::user, User::name).label("Author"),
                SelectFilter::new(Post::status).options(STATUSES).multiple(),
                QueryFilter::new("mine").label("My posts").toggle(),
            ))
            .filters_layout(FiltersLayout::AboveContent)
            .cursor_paginate()
            .searchable([Post::id])
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Publish>().group(
            ActionGroup::new()
                .add::<ChangeAuthor>()
                .add_url(open_original())
                .add::<EditAction>()
                .add::<DeleteAction>(),
        )
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<PublishSelected>().add::<DeleteBulkAction>()
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<TagsRelationManager>()
    }
}

/// The children of the post's category, which its subcategory is one of.
pub async fn subcategories(category: i64) -> laravel::Result<impl IntoIterator<Item = (i64, String)>> {
    let children = Category::query()
        .filter(Category::parent_id.eq(category))
        .order_by(Category::name.asc())
        .get()
        .await?;
    Ok(children.into_iter().map(|child| (child.id, child.name)))
}

async fn unique_slug(post: &Post) -> laravel::Result<()> {
    let taken = Post::query()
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
