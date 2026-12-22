//! The panel's login page, which a public deployment of the demo fills in with the account that its visitors share.

use halogen::accounts::{Login, LoginFields};
use halogen::form::Form;

use crate::models::User;

/// The panel's login page, whose visitors on a public deployment of the demo only press "Log in".
pub struct StaffLogin;

impl Login for StaffLogin {
    type User = User;
    type Data = ();

    fn form(form: Form<()>, mut fields: LoginFields<()>) -> Form<()> {
        if let Some((email, password)) = shared_account() {
            fields.login = fields.login.default(email);
            fields.password = fields.password.default(password);
        }
        form.components(fields)
    }
}

/// The account that a public deployment of the demo hands every visitor, from `DEMO_LOGIN_EMAIL` and
/// `DEMO_LOGIN_PASSWORD`, which no one else's deployment sets.
pub fn shared_account() -> Option<(String, String)> {
    Some((
        std::env::var("DEMO_LOGIN_EMAIL").ok()?,
        std::env::var("DEMO_LOGIN_PASSWORD").ok()?,
    ))
}
