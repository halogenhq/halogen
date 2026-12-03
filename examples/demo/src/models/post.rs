use laravel::auth::{Access, policy};
use laravel::model::{
    BelongsTo, BelongsToMany, Changes, Draft, Faker, HasMany, Hooks, IntoCreate, create, factory, model,
};
use laravel::str::Str;
use laravel::time::{Timestamp, civil};

use crate::models::{Comment, Tag, User};

/// The slug is never a form field: the hooks keep it in sync with the title.
#[model(hooks)]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    /// The user who reviews the post, among those the user resource's scope gives the writer.
    pub reviewer_id: Option<i64>,
    pub title: String,
    pub slug: String,
    pub body: Option<String>,
    #[default]
    pub published: bool,
    #[default]
    pub featured: bool,
    pub published_at: Option<Timestamp>,
    /// One of `draft`, `review` and `published`: the post form's options.
    #[default]
    pub status: String,
    pub expires_on: Option<civil::Date>,
    /// Minutes.
    pub reading_time: Option<i32>,
    /// One of `public`, `members` and `private`: the post form's radio options.
    #[default]
    pub visibility: String,
    pub starts_on: Option<civil::Date>,
    /// Where the post was written: `panel` when in the admin panel, through its hidden field, and
    /// `import` otherwise.
    #[default]
    pub source: String,
    #[default]
    pub comments_enabled: bool,
    /// Always `false`: the post form declines sponsored posts.
    #[default]
    pub sponsored: bool,
    /// What the post cost to write, in US dollars, which only admins see.
    pub cost: Option<f64>,
    /// Where an imported post was first published. Only an import sets it: the post form shows it
    /// disabled.
    pub canonical_url: Option<String>,
    pub category_id: Option<i64>,
    /// A child of the post's category, among which the post form offers the category's.
    pub subcategory_id: Option<i64>,
    /// The path of the post's cover image on the `local` disk, which the post form uploads.
    pub cover: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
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

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> Access {
        if user.email.ends_with("@readonly.test") {
            Access::deny("You can't create posts.")
        } else {
            Access::allow()
        }
    }

    /// Anyone may read a published post, and their own drafts. The View page is read-only, so a
    /// published post of someone else opens there rather than on the edit page. `@ghostwriter.test`
    /// users edit their own posts but may view none, which keeps their private covers from them.
    pub fn view(user: &User, post: &Post) -> bool {
        !user.email.ends_with("@ghostwriter.test") && (post.published || post.user_id == user.id)
    }

    pub fn update(user: &User, post: &Post) -> Access {
        if post.user_id == user.id {
            Access::allow()
        } else {
            Access::deny("You can only edit your own posts.")
        }
    }

    pub fn publish(user: &User, post: &Post) -> Access {
        if post.user_id == user.id {
            Access::allow()
        } else {
            Access::deny("You can only publish your own posts.")
        }
    }

    /// Only admins see what posts cost: the posts table leaves the column out for anyone else.
    pub fn view_cost(user: &User) -> bool {
        user.is_admin()
    }

    /// `@contributor.test` users neither see nor set whether a post is featured.
    pub fn feature(user: &User) -> bool {
        !user.is_contributor()
    }

    /// `@contributor.test` users see a post's reviewer, but can't choose one.
    pub fn assign_reviewer(user: &User) -> bool {
        !user.is_contributor()
    }

    pub fn delete(user: &User, post: &Post) -> Access {
        if post.user_id != user.id {
            Access::deny("You can only delete your own posts.")
        } else if post.published {
            Access::deny("Unpublish the post before deleting it.")
        } else {
            Access::allow()
        }
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            user: User::factory(),
            title: fake.sentence(),
            body: fake.paragraph(),
        })
    }

    pub fn published(self) -> Self {
        self.state(|post, _| post.published(true).published_at(laravel::now()))
    }
}
