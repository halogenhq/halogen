use laravel::auth::{Access, policy};
use laravel::model::{BelongsToMany, model};
use laravel::time::Timestamp;

use crate::models::{Post, User};

/// A topic that posts are tagged with, through the `post_tag` join table.
#[model]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub posts: BelongsToMany<Post>,
}

halogen::columns!(Tag);

pub struct TagPolicy;

#[policy]
impl TagPolicy {
    /// `@posts-only.test` users keep the tags a post has, but can't add others.
    pub fn view_any(user: &User) -> Access {
        if user.email.ends_with("@posts-only.test") {
            Access::deny("You can only manage posts.")
        } else {
            Access::allow()
        }
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _tag: &Tag) -> bool {
        true
    }

    pub fn delete(_user: &User, _tag: &Tag) -> bool {
        true
    }
}
