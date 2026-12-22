use laravel::auth::{Access, policy};
use laravel::lang;

use crate::models::User;

/// The publisher's titles, which the admins launch and keep: a title's name, tagline, logo and accent
/// are the publisher's, not a section editor's.
pub struct PublicationPolicy;

#[policy]
impl PublicationPolicy {
    /// Launches a new title, from the page that registers one.
    pub fn create(user: &User) -> Access {
        publishes(user)
    }

    /// Edits the current title's profile.
    pub fn update(user: &User) -> Access {
        publishes(user)
    }
}

fn publishes(user: &User) -> Access {
    if user.is_admin() {
        Access::allow()
    } else {
        Access::deny(lang::get!("The publisher's admins look after its titles."))
    }
}
