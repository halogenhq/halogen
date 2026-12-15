use halogen::action::{Actions, DeleteAction};
use halogen::form::{Form, Hidden, Operation, RichEditor, TextInput, Textarea, ToggleButtons};
use halogen::i18n::Catalog;
use halogen::table::{Sort, Table, TextColumn};
use halogen::{Color, HasColor, HasIcon, HasOptions, Icon};
use laravel::db::Builder;

use super::Portal;
use crate::admin::actions::SubmitForReview;
use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, Publication, Stage, User};

/// A contributor's own pitches and drafts in the portal, under the publication they write for: the posts that the
/// editors haven't published yet, from the idea they pitch to the draft that the editors review. A draft goes to the
/// editors from the primary button of its edit page. Its labels, its fields', its columns' and its button's come from
/// the [`Portal`] catalog, in the writer's language.
#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    tenant = Publication,
    tenant_ownership_relationship = Post::publication_id,
    slug = "drafts",
    model_label = Portal::Post,
    plural_model_label = Portal::Posts,
    navigation_label = Portal::MyPosts,
    navigation_icon = Icon::PenLine,
    // The portal opens on the drafts, so their item leads its top bar, before the Calendar.
    navigation_sort = 1,
    version = Post::lock_version,
    record_title_attribute = Post::title
)]
impl halogen::ResourceHooks for DraftResource {
    /// The writer's own posts that aren't out yet. A published post belongs to the editors, in `/admin`.
    fn query(query: Builder<Post>, user: Option<&User>, _: &()) -> Builder<Post> {
        let Some(user) = user else {
            return halogen::reaches_nothing(query);
        };
        query
            .filter(Post::user_id.eq(user.id))
            .filter(Post::published.eq(false))
    }

    /// A writer keeps as many unpublished posts here as in `/admin`.
    async fn before_create(_input: &(), user: &User) -> laravel::Result<()> {
        let drafts = Post::query()
            .filter(Post::user_id.eq(user.id))
            .filter(Post::published.eq(false))
            .count()
            .await?;
        if drafts >= PostResource::MAX_DRAFTS {
            return Err(laravel::abort_with(
                409,
                Portal::TooManyDrafts.message_with(&[("count", &drafts)]),
            ));
        }
        Ok(())
    }

    async fn after_create(post: &Post, _input: &(), _user: &User) -> laravel::Result<()> {
        unique_slug(post).await
    }

    async fn after_save(post: &Post, _input: &(), _user: &User) -> laravel::Result<()> {
        unique_slug(post).await
    }

    /// A writer pitches an idea or starts a draft; an editor commissions a pitch and reviews a draft in `/admin`.
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            Hidden::fill_on_create(Post::user_id, |user: &User| user.id),
            TextInput::new(Post::title)
                .label(Portal::Title)
                .required()
                .max_length(255)
                .autofocus(),
            ToggleButtons::new(Post::stage)
                .label(Portal::Stage)
                .options(Stage::options().into_iter().filter(|(stage, _)| STARTS.contains(stage)))
                .colors(STARTS.map(|stage| (stage, stage.color())))
                .icons(STARTS.map(|stage| (stage, stage.icon())))
                .default(Stage::Pitch)
                .grouped()
                .hidden_on(Operation::Edit),
            Textarea::new(Post::excerpt)
                .label(Portal::Excerpt)
                .rows(3)
                .autosize()
                .max_length(500),
            // The article's images stay on the private disk beside those that the editors attach in `/admin`.
            RichEditor::new(Post::content)
                .label(Portal::Content)
                .file_attachments_disk("local")
                .file_attachments_directory("posts"),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextColumn::new(Post::title)
                    .label(Portal::Title)
                    .description(Post::excerpt)
                    .searchable()
                    .sortable()
                    .card_title(),
                TextColumn::new(Post::stage)
                    .label(Portal::Stage)
                    .badge()
                    .labels(Stage::options())
                    .colors(Stage::colors())
                    .card_badge(),
                TextColumn::new(Post::updated_at)
                    .label(Portal::Updated)
                    .since()
                    .sortable()
                    .card_meta(),
            ))
            .default_sort_by([Sort::desc(Post::updated_at)])
    }

    /// The draft goes to the editors from the primary button of its edit page, in the portal's words, under the
    /// same rule, confirmation and toast as from its row in `/admin`, and a pitch that the editors turned down goes from
    /// there too.
    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<DeleteAction>()
            .add_with::<SubmitForReview>(|action| action.label(Portal::SubmitForReview).button().color(Color::Primary))
    }
}

/// The stages a writer starts a post at: the editors take it on from there.
const STARTS: [Stage; 2] = [Stage::Pitch, Stage::Draft];

/// The website addresses a post by the slug that the model's hooks derive from its title, so only the saved draft
/// tells whether another post has it. The panel's transaction rolls the save back when it does.
async fn unique_slug(post: &Post) -> laravel::Result<()> {
    let taken = Post::query()
        .filter(Post::slug.eq(post.slug.as_str()))
        .filter(Post::id.ne(post.id))
        .exists()
        .await?;
    if taken {
        return Err(laravel::abort_with(
            409,
            Portal::SlugTaken.message_with(&[("slug", &post.slug)]),
        ));
    }
    Ok(())
}
