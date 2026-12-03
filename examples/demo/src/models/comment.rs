use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Post, User};

/// A reader's comment on a post, which the posts table counts.
#[model]
pub struct Comment {
    pub id: i64,
    pub post_id: i64,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub post: BelongsTo<Post>,
}

halogen::columns!(Comment);

pub struct CommentPolicy;

#[policy]
impl CommentPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    /// `@readonly.test` gives the demo a concrete denial to test the comment wizard's steps against.
    pub fn create(user: &User) -> Access {
        if user.email.ends_with("@readonly.test") {
            Access::deny("You can't write comments.")
        } else {
            Access::allow()
        }
    }

    pub fn update(_user: &User, _comment: &Comment) -> bool {
        true
    }

    pub fn delete(_user: &User, _comment: &Comment) -> bool {
        true
    }
}
