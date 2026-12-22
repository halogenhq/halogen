//#region getting-started/tutorial/set-up-8
use laravel::auth::policy;

use crate::models::User;

/// Who may enter the panel, beside what each resource's policy lets them do there.
pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    /// The whole team: every user is an admin or one of the staff.
    pub fn view_panel(_user: &User) -> bool {
        true
    }
}
//#endregion getting-started/tutorial/set-up-8
