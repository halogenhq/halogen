use laravel::auth::{Access, policy};
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::User;

/// Found by its slug in URLs, as in `/admin/categories/news/edit`.
#[model(route_key = "slug")]
pub struct Category {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

halogen::columns!(Category);

pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    /// `@posts-only.test` gives the demo a concrete denial of the list to test against.
    pub fn view_any(user: &User) -> Access {
        if user.email.ends_with("@posts-only.test") {
            Access::deny("You can only manage posts.")
        } else {
            Access::allow()
        }
    }

    pub fn create(user: &User) -> Access {
        if user.email.ends_with("@readonly.test") {
            Access::deny("You can't create categories.")
        } else {
            Access::allow()
        }
    }

    pub fn update(_user: &User, _category: &Category) -> bool {
        true
    }

    pub fn delete(_user: &User, _category: &Category) -> bool {
        true
    }
}
