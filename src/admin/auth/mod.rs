//! The panel's login page, which tells whoever lands on it that the panel is the staff's.

use halogen::Status;
use halogen::auth::{Login, LoginFields};
use halogen::form::{Callout, Form};

use crate::models::User;

/// The panel's login page: the login form under a notice that the panel is for the magazine's staff,
/// which reminds a new colleague that their invitation sets their password.
pub struct StaffLogin;

impl Login for StaffLogin {
    type User = User;
    type Data = ();

    fn form(mut form: Form<()>, mut fields: LoginFields<()>) -> Form<()> {
        // A public deployment of the demo hands its visitors an account, so they only press "Log in", and tells
        // them what sharing it means, such as when its data resets.
        if let Some((email, password)) = shared_account() {
            fields.login = fields.login.default(email);
            fields.password = fields.password.default(password);
        }
        if let Ok(notice) = std::env::var("DEMO_NOTICE") {
            form = form.components((Callout::new("A public demo")
                .description(notice)
                .status(Status::Warning),));
        }
        form.components((Callout::new("For The Forge's staff")
            .description("New colleagues set their password from the link in their invitation.")
            .status(Status::Info),))
            .components(fields)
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
