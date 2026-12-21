//#region widgets/index/write-a-widget-5
use laravel::auth::policy;

use crate::models::User;

/// What the dashboards show to whom.
pub struct ReportPolicy;

#[policy]
impl ReportPolicy {
    pub fn view_revenue(user: &User) -> bool {
        user.is_admin()
    }
}
//#endregion widgets/index/write-a-widget-5
