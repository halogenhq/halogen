use laravel::auth::policy;

use crate::models::User;

pub struct AdminPolicy;

/// Lets users with a verified email address into the panel, in the local environment only.
/// Replace it with your own rule, such as an `is_admin` column.
#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> bool {
        laravel::config().app.env.is_local() && user.email_verified_at.is_some()
    }
}
