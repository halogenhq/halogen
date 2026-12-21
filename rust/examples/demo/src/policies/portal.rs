use halogen::i18n::Catalog;
use laravel::auth::{Access, policy};

use crate::models::{Records, Role, User};

/// The contributors' portal at `/write`, where the magazine's writers pitch and draft their posts.
pub struct PortalPolicy;

#[policy]
impl PortalPolicy {
    /// The writers, staff and freelance: the editors, the community team and the board work in `/admin`.
    pub fn view_portal(user: &User) -> Access {
        if user.role.is_writer() {
            Access::allow()
        } else {
            Access::deny(Records::PortalForWriters.message())
        }
    }

    /// A freelance writer may leave the magazine from their portal profile, and their posts pass to an editor. A
    /// staff writer's account closes with their contract, from the Staff list.
    pub fn delete_own_account(user: &User) -> Access {
        if user.role == Role::Contributor {
            Access::allow()
        } else {
            Access::deny(Records::AdminsCloseStaffAccounts.message())
        }
    }
}
