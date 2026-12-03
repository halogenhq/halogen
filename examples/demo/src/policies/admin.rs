use laravel::auth::{Access, policy};

use crate::models::User;

pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    /// Everyone but the `@outsider.test` users. The panel's email verification keeps unverified users
    /// on its prompt.
    pub fn view_panel(user: &User) -> bool {
        !user.email.ends_with("@outsider.test")
    }

    /// The sidebar's link to the website, which authors don't get.
    pub fn view_website(user: &User) -> bool {
        !user.is_author()
    }

    /// The profile page, which `@readonly.test` users may not open.
    pub fn edit_profile(user: &User) -> Access {
        if user.email.ends_with("@readonly.test") {
            Access::deny("You can't edit your profile.")
        } else {
            Access::allow()
        }
    }
}
