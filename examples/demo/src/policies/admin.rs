use laravel::auth::policy;

use crate::models::User;

pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> bool {
        user.email_verified_at.is_some()
    }

    /// The sidebar's link to the website, which authors don't get.
    pub fn view_website(user: &User) -> bool {
        !user.is_author()
    }
}
