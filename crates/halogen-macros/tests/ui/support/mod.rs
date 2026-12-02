//! Models and a policy for the resources under test, as a host app declares them.

use laravel::auth::{Access, Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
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

/// Found by its slug, with a column that a create may leave to its default.
#[model(route_key = "slug")]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub slug: String,
    #[default]
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

halogen::columns!(User, Post, Category);

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn view(user: &User, post: &Post) -> bool {
        post.published || post.user_id == user.id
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

pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _category: &Category) -> bool {
        true
    }

    pub fn delete(_user: &User, _category: &Category) -> bool {
        true
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _record: &User) -> bool {
        true
    }

    pub fn delete(user: &User, record: &User) -> bool {
        user.id != record.id
    }
}
