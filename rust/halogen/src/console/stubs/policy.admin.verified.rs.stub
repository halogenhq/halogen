use laravel::auth::policy;
use laravel::config::app::Environment;

use crate::models::User;

pub struct AdminPolicy;

/// Lets users with a verified email address into the panel, in local development and in tests only.
/// Replace it with your own rule, such as an `is_admin` column.
#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> bool {
        matches!(laravel::config().app.env, Environment::Local | Environment::Testing)
            && user.email_verified_at.is_some()
    }
}
