use laravel::auth::{Access, policy};
use laravel::model::{
    BelongsTo, BelongsToMany, Changes, Draft, Faker, HasMany, Hooks, IntoCreate, create, factory, model,
};
use laravel::str::Str;
use laravel::time::{Timestamp, civil};
use serde::{Deserialize, Serialize};

use crate::models::{Category, Comment, Role, Tag, User};

/// Where a post is in the editorial workflow, before it's published.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// An idea the writer proposes, which an editor commissions or turns down.
    Pitch,
    Draft,
    InReview,
    /// Reviewed and ready to publish.
    Ready,
}

/// Who may read a published post on the website.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Public,
    /// Readers who are signed in.
    Members,
    /// Only the staff.
    Private,
}

/// An article of the magazine, from pitch to publication. The slug is never a form field: the hooks
/// keep it in sync with the title.
#[model(hooks)]
pub struct Post {
    pub id: i64,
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
}

halogen::columns!(Post);

impl Hooks for Post {
    async fn creating(post: &mut Draft<Self>) -> laravel::Result<()> {
        if let Some(slug) = post.get(Post::title).map(|title| title.slug()) {
            post.set(Post::slug, slug);
        }
        Ok(())
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        if changes.has(Post::title) {
            self.slug = self.title.slug();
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

    /// Contributors open no View page, which would show a licensed cover they may not use.
    pub fn view(user: &User, _post: &Post) -> bool {
        user.role != Role::Contributor
    }

    pub fn create(user: &User) -> Access {
        match user.role.can_edit() || user.role.is_writer() {
            true => Access::allow(),
            false => Access::deny("You don't write posts."),
        }
    }

    pub fn update(user: &User, post: &Post) -> Access {
        if user.role.can_edit() || (user.role.is_writer() && post.user_id == user.id) {
            Access::allow()
        } else {
            Access::deny("You can only edit your own posts.")
        }
    }

    pub fn delete(user: &User, post: &Post) -> Access {
        if post.published {
            Access::deny("Unpublish the post before deleting it.")
        } else if user.role.can_edit() || (user.role.is_writer() && post.user_id == user.id) {
            Access::allow()
        } else {
            Access::deny("You can only delete your own posts.")
        }
    }

    /// Editors publish any post and authors their own; an editor publishes a contributor's.
    pub fn publish(user: &User, post: &Post) -> Access {
        match user.role {
            Role::Admin | Role::Editor => Access::allow(),
            Role::Author if post.user_id == user.id => Access::allow(),
            Role::Contributor => Access::deny("An editor publishes your posts."),
            _ => Access::deny("You can only publish your own posts."),
        }
    }

    /// Hands a post to another writer.
    pub fn change_author(user: &User, _post: &Post) -> Access {
        match user.role.can_edit() {
            true => Access::allow(),
            false => Access::deny("An editor hands posts over."),
        }
    }

    /// Pins a post to the home page.
    pub fn feature(user: &User) -> bool {
        user.role.can_edit()
    }

    /// Chooses a post's reviewer, whom writers see but can't change.
    pub fn assign_reviewer(user: &User) -> bool {
        user.role.can_edit()
    }

    /// Sees what the magazine pays for posts.
    pub fn view_fee(user: &User) -> bool {
        user.is_admin()
    }
}

#[factory(Post)]
pub struct PostFactory;

/// An unpublished draft of a new editor's.
impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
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
