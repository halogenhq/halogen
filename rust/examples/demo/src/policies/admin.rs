use laravel::auth::{Access, policy};
use laravel::lang;

use crate::models::{Role, User};

/// What the panel itself lets each role do, beside the resources' policies.
pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    /// Every staff member. The panel's email verification keeps those who haven't verified their
    /// address, such as an invitee, on its prompt.
    pub fn view_panel(_user: &User) -> bool {
        true
    }

    /// Admins and editors, who publish, change settings and manage staff, log in with a second factor:
    /// the panel sends one without it to set one up before anything else.
    pub fn requires_multi_factor_authentication(user: &User) -> bool {
        user.role.can_edit()
    }

    /// The traffic, in the external analytics tool that editors and admins read.
    pub fn view_analytics(user: &User) -> bool {
        user.role.can_edit()
    }

    /// The Activity page, where the editor-in-chief and the publisher review the newsroom's changes,
    /// and the board members and analysts read them, each without the records they may not see.
    pub fn view_activity(user: &User) -> bool {
        matches!(user.role, Role::Admin | Role::Viewer)
    }

    /// The log as a file leaves the newsroom, which the editor-in-chief alone decides.
    pub fn export_activity(user: &User) -> bool {
        user.role == Role::Admin
    }

    /// The house style, which writers and their editors follow.
    pub fn view_style_guide(user: &User) -> bool {
        matches!(user.role, Role::Editor | Role::Author | Role::Contributor)
    }

    /// The publication's settings, which editors and admins change, and viewers and authors read.
    pub fn view_settings(user: &User) -> Access {
        if user.role.can_edit() || matches!(user.role, Role::Viewer | Role::Author) {
            Access::allow()
        } else {
            Access::deny(lang::get!("The editors keep the publication's settings"))
        }
    }

    pub fn update_settings(user: &User) -> bool {
        user.role.can_edit()
    }

    /// Shares a saved screen with the newsroom, which the editors and the admins do.
    pub fn share_screens(user: &User) -> bool {
        matches!(user.role, Role::Editor | Role::Admin)
    }

    /// Sends new staff a link to set their password.
    pub fn invite_staff(user: &User) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny(lang::get!("Only admins invite staff"))
        }
    }

    /// Nobody deletes their own account in the newsroom: an admin closes a staff account from the Staff list, and a
    /// freelance writer deletes theirs in the portal.
    pub fn delete_own_account(user: &User) -> Access {
        if user.role == Role::Contributor {
            Access::deny(lang::get!(
                "A freelance writer deletes their account in the writers' portal"
            ))
        } else {
            Access::deny(lang::get!("An admin closes a staff account from the Staff list"))
        }
    }
}
