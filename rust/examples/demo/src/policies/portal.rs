use laravel::auth::{Access, policy};
use laravel::lang;

use crate::models::{Role, User};

/// The contributors' portal at `/write`, where the magazine's writers pitch and draft their posts.
pub struct PortalPolicy;

#[policy]
impl PortalPolicy {
    /// The writers, staff and freelance: the editors, the community team and the board work in `/admin`.
    pub fn view_portal(user: &User) -> Access {
        if user.role.is_writer() {
            Access::allow()
        } else {
            Access::deny(lang::get!("The portal is for the magazine's writers."))
        }
    }

    /// A freelance writer may leave the magazine from their portal profile, and their posts pass to an editor. A
    /// staff writer's account closes with their contract, from the Staff list.
    pub fn delete_own_account(user: &User) -> Access {
        if user.role == Role::Contributor {
            Access::allow()
        } else {
            Access::deny(lang::get!("An admin closes a staff account from the Staff list."))
        }
    }
}
