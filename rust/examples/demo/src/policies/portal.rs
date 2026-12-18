use halogen::i18n::Catalog;
use laravel::auth::{Access, policy};

use crate::models::{Records, User};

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
}
