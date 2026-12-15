use app::*;
//#region upgrade/0-4/lengths-of-time-before
use halogen::auth::EmailAuthentication;

use crate::models::User;

pub fn mailed_codes() -> EmailAuthentication<User> {
    EmailAuthentication::new().code_expiry_minutes(10)
}
//#endregion upgrade/0-4/lengths-of-time-before

fn main() {}
