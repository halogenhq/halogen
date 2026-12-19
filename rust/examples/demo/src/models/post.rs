use halogen::i18n::Catalog;
use laravel::auth::{Access, policy};
use laravel::db::Condition;
use laravel::model::{
    BelongsTo, BelongsToMany, Changes, Draft, Faker, HasMany, Hooks, IntoCreate, MorphMany, create, factory, model,
};
use laravel::str::Str;
use laravel::time::{Dates, Timestamp, ToSpan, civil, today};
use serde::{Deserialize, Serialize};

use crate::models::{Category, Comment, Issue, Publication, Records, Role, Tag, User};

/// Where a post is in the editorial workflow, before it's published. Its label, color and icon are
/// the same in the form's buttons, the list's badges and the View page's.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    laravel::Enum,
    halogen::HasLabel,
    halogen::HasColor,
    halogen::HasIcon,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// An idea the writer proposes, which an editor commissions or turns down.
    #[label(Records::StagePitch)]
    #[color(Gray)]
    #[icon(Lightbulb)]
    Pitch,
    #[label(Records::StageDraft)]
    #[color(Gray)]
    #[icon(PencilLine)]
    Draft,
    #[label(Records::StageInReview)]
    #[color(Warning)]
    #[icon(ScanEye)]
    InReview,
    /// Reviewed and ready to publish.
    #[label(Records::StageReady)]
    #[color(Success)]
    #[icon(CircleCheck)]
    Ready,
}

/// Who may read a published post on the website, which the form's radio describes and the View page
/// shows as an icon.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    laravel::Enum,
    halogen::HasLabel,
    halogen::HasColor,
    halogen::HasIcon,
    halogen::HasDescription,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    #[label(Records::VisibilityPublic)]
    #[color(Success)]
    #[icon(Globe)]
    #[description(Records::VisibilityPublicDescription)]
    Public,
    #[label(Records::VisibilityMembers)]
    #[color(Info)]
    #[icon(Users)]
    #[description(Records::VisibilityMembersDescription)]
    Members,
    #[label(Records::VisibilityPrivate)]
    #[color(Gray)]
    #[icon(Lock)]
    #[description(Records::VisibilityPrivateDescription)]
    Private,
}

/// An article of the magazine, from pitch to publication. The slug is never a form field: the hooks
/// keep it in sync with the title, and date each review that the post enters. They also hold publishing and the choice of reviewer to the policy
/// on every write that a staff member makes, whether from the form, an action or a relation manager.
#[model(hooks)]
pub struct Post {
    pub id: i64,
    /// The title that the post belongs to.
    pub publication_id: i64,
    /// The writer.
    pub user_id: i64,
    /// The staff member who reviews the post before it's published.
    pub reviewer_id: Option<i64>,
    pub category_id: Option<i64>,
    /// A child of the post's category.
    pub subcategory_id: Option<i64>,
    /// The headline, which is also the page's `h1`.
    pub title: String,
    pub slug: String,
    /// The title search engines show, which follows the headline until an editor shortens it.
    pub seo_title: Option<String>,
    /// The teaser under the headline, which a post needs before it's ready.
    pub excerpt: Option<String>,
    /// The article as HTML, with its images on the private `local` disk.
    pub content: Option<String>,
    /// The path of the cover photo on the private `local` disk: photos are licensed, so previews are
    /// signed.
    pub cover: Option<String>,
    /// Whether the magazine holds the rights to the cover, which nobody uploads without.
    #[default]
    pub cover_licensed: bool,
    #[default]
    pub stage: Stage,
    /// When the post last entered review.
    pub submitted_at: Option<Timestamp>,
    #[default]
    pub published: bool,
    pub published_at: Option<Timestamp>,
    /// The last day the website shows the post, such as a time-limited offer's.
    pub expires_on: Option<civil::Date>,
    #[default]
    pub visibility: Visibility,
    #[default]
    pub comments_enabled: bool,
    /// Pinned to the top of the home page by an editor.
    #[default]
    pub featured: bool,
    /// Minutes.
    pub reading_time: Option<i32>,
    /// What the magazine pays a freelance writer for the post, in VND, which only admins see. Staff
    /// writers' posts carry none.
    pub fee: Option<i64>,
    /// Where a syndicated post first ran, which only the posts import sets.
    pub canonical_url: Option<String>,
    /// Counts the saves, so that a writer's save that an editor's overtook is a conflict, even
    /// within the same second.
    #[default]
    pub lock_version: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub publication: BelongsTo<Publication>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to(foreign_key = "reviewer_id")]
    pub reviewer: BelongsTo<Option<User>>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
    #[belongs_to(foreign_key = "subcategory_id")]
    pub subcategory: BelongsTo<Option<Category>>,
    #[has_many]
    pub comments: HasMany<Comment>,
    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
    /// The newsletter's issues that lead with the post.
    #[morph_many(Issue::lead)]
    pub issues: MorphMany<Issue>,
}

impl Post {
    /// Whether the website shows the post to anyone now: published, visible to every reader, past its
    /// publication time and not past its last day.
    pub fn is_public(&self) -> bool {
        let now = laravel::now();
        self.published
            && self.visibility == Visibility::Public
            && self.published_at.is_none_or(|at| at <= now.timestamp())
            && self.expires_on.is_none_or(|last| last >= now.date())
    }

    /// The posts published since the quarter began, in UTC.
    pub fn was_published_this_quarter() -> Condition {
        let today = today();
        let quarter = today
            .first_of_month()
            .minus(((today.month() - 1) % 3).months())
            .at(0, 0, 0, 0)
            .in_tz("UTC")
            .expect("UTC has every midnight");
        Post::published.eq(true)
            & Post::published_at.ge(quarter.timestamp())
            & Post::published_at.le(laravel::now().timestamp())
    }
}

impl Hooks for Post {
    async fn creating(post: &mut Draft<Self>) -> laravel::Result<()> {
        if let Some(slug) = post.get(Post::title).map(|title| title.slug()) {
            post.set(Post::slug, slug);
        }
        if post.get(Post::stage) == Some(&Stage::InReview) && post.get(Post::submitted_at).is_none_or(Option::is_none) {
            post.set(Post::submitted_at, Some(laravel::now().timestamp()));
        }
        let publishes = post.get(Post::published) == Some(&true);
        let reviewed = post.get(Post::reviewer_id).is_some_and(Option::is_some);
        if (publishes || reviewed)
            && let Some(user) = User::acting().await?
        {
            if publishes {
                publishing(&user, post.get(Post::user_id).copied().unwrap_or(user.id)).authorize()?;
            }
            if reviewed {
                PostPolicy::assign_reviewer(&user).authorize()?;
            }
        }
        Ok(())
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        if changes.has(Post::title) {
            self.slug = self.title.slug();
        }
        if changes.has(Post::stage) && self.stage == Stage::InReview {
            self.submitted_at = Some(laravel::now().timestamp());
        }
        let publishes = changes.has(Post::published) && self.published;
        let reviews = changes.has(Post::reviewer_id);
        if (publishes || reviews)
            && let Some(user) = User::acting().await?
        {
            if publishes {
                PostPolicy::publish(&user, self).authorize()?;
            }
            if reviews {
                PostPolicy::assign_reviewer(&user).authorize()?;
            }
        }
        Ok(())
    }
}

/// Editors and admins handle every post; writers reach only their own, through the resource's
/// `query`. Moderators and viewers read posts but write none. A published post must be unpublished
/// before it's deleted.
pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    /// Editors share their views of the posts with the newsroom, such as the week's tutorials that
    /// the desk works through.
    pub fn share_views(user: &User) -> bool {
        user.role.can_edit()
    }

    /// Contributors open no View page, which would show a licensed cover they may not use.
    pub fn view(user: &User, _post: &Post) -> bool {
        user.role != Role::Contributor
    }

    /// Talks a post over in its review thread: its writer and the editors. The board and the
    /// moderators read the thread but write in it no more than in the post.
    pub fn discuss(user: &User, post: &Post) -> Access {
        if user.role.can_edit() || (user.role.is_writer() && post.user_id == user.id) {
            Access::allow()
        } else {
            Access::deny(Records::WriterAndEditorsDiscuss.message())
        }
    }

    pub fn create(user: &User) -> Access {
        if user.role.can_edit() || user.role.is_writer() {
            Access::allow()
        } else {
            Access::deny(Records::NoPosts.message())
        }
    }

    pub fn update(user: &User, post: &Post) -> Access {
        if user.role.can_edit() || (user.role.is_writer() && post.user_id == user.id) {
            Access::allow()
        } else {
            Access::deny(Records::EditOwnPosts.message())
        }
    }

    pub fn delete(user: &User, post: &Post) -> Access {
        if post.published {
            Access::deny(Records::UnpublishFirst.message())
        } else if user.role.can_edit() || (user.role.is_writer() && post.user_id == user.id) {
            Access::allow()
        } else {
            Access::deny(Records::DeleteOwnPosts.message())
        }
    }

    /// Turns a post's publication on, from the form or an action: editors publish any post and
    /// authors their own; an editor publishes a contributor's.
    pub fn publish(user: &User, post: &Post) -> Access {
        publishing(user, post.user_id)
    }

    /// Publishes the posts they reach at all, which is an author's own: the form's publishing fields
    /// are read-only to anyone else.
    pub fn publish_posts(user: &User) -> Access {
        match user.role {
            Role::Admin | Role::Editor | Role::Author => Access::allow(),
            Role::Contributor => Access::deny(Records::EditorPublishes.message()),
            Role::Moderator | Role::Viewer => Access::deny(Records::PublishOwnPosts.message()),
        }
    }

    /// Hands a post to another writer.
    pub fn change_author(user: &User, _post: &Post) -> Access {
        if user.role.can_edit() {
            Access::allow()
        } else {
            Access::deny(Records::EditorHandsOver.message())
        }
    }

    /// Files the syndication partners' new articles as drafts.
    pub fn sync_partner_feed(user: &User) -> Access {
        if user.role.can_edit() {
            Access::allow()
        } else {
            Access::deny(Records::EditorSyncsFeed.message())
        }
    }

    /// Pins a post to the home page.
    pub fn feature(user: &User) -> bool {
        user.role.can_edit()
    }

    /// Chooses or releases a post's reviewer, on the form or the Reviews manager. Writers see the
    /// reviewer but can't change it.
    pub fn assign_reviewer(user: &User) -> Access {
        if user.role.can_edit() {
            Access::allow()
        } else {
            Access::deny(Records::EditorChoosesReviewer.message())
        }
    }

    /// Sees what the magazine pays for posts.
    pub fn view_fee(user: &User) -> bool {
        user.is_admin()
    }

    /// Reads the list of posts without acting on it.
    pub fn read_only(user: &User) -> bool {
        user.role == Role::Viewer
    }
}

/// Whether `user` may publish a post that `author` writes. The model's hooks ask it of every write a
/// staff member makes, so that no form, action or manager publishes around the policy.
fn publishing(user: &User, author: i64) -> Access {
    let access = PostPolicy::publish_posts(user);
    if access.allowed() && !user.role.can_edit() && author != user.id {
        return Access::deny(Records::PublishOwnPosts.message());
    }
    access
}

#[factory(Post)]
pub struct PostFactory;

/// An unpublished draft of a new editor's.
impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            publication: Publication::factory(),
            user: User::factory(),
            title: fake.sentence(),
            excerpt: fake.sentence(),
            content: format!("<p>{}</p>", fake.paragraph()),
            stage: Stage::Draft,
        })
    }

    pub fn stage(self, stage: Stage) -> Self {
        self.state(move |post, _| post.stage(stage))
    }

    pub fn published(self) -> Self {
        self.state(|post, _| post.stage(Stage::Ready).published(true).published_at(laravel::now()))
    }
}
