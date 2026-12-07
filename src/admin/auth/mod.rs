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

    fn form(form: Form<()>, mut fields: LoginFields<()>) -> Form<()> {
        // A public deployment of the demo hands its visitors an account, so they only press "Log in".
        if let (Ok(email), Ok(password)) = (std::env::var("DEMO_LOGIN_EMAIL"), std::env::var("DEMO_LOGIN_PASSWORD")) {
            fields.login = fields.login.default(email);
            fields.password = fields.password.default(password);
        }
        form.components((Callout::new("For The Forge's staff")
            .description("New colleagues set their password from the link in their invitation.")
            .status(Status::Info),))
            .components(fields)
    }
}
