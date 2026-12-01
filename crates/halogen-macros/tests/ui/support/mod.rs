//! Models and a policy for the resources under test, as a host app declares them.

use laravel::auth::{Access, policy};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

#[model]
pub struct User {
    pub id: i64,
    pub name: String,
    #[serde(skip)]
    pub password: PasswordHash,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub body: Option<String>,
    #[default]
    pub published: bool,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

halogen::columns!(User, Post);

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(user: &User, post: &Post) -> Access {
        if post.user_id == user.id {
            Access::allow()
        } else {
            Access::deny("Not your post.")
        }
    }

    pub fn delete(user: &User, post: &Post) -> bool {
        post.user_id == user.id
    }
}
