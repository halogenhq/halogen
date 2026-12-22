use halogen::Status;
use halogen::accounts::{NewAccount, Registration, RegistrationFields};
use halogen::form::{Callout, Form};
use halogen::json::Value;
use laravel::http::Request;
use laravel::lang;
use laravel::model::create;

use crate::models::{Role, User};

/// The portal's sign-up, where a freelance writer opens their account with their name, email and password. They
/// join as a contributor of no publication: the panel holds them on its email verification prompt until they open
/// its link, and an editor adds them to the titles they write for.
pub struct SignUpPage;

impl Registration for SignUpPage {
    type User = User;
    type Data = ();

    fn form(form: Form<()>, fields: RegistrationFields<()>) -> Form<()> {
        let RegistrationFields {
            name,
            login,
            password,
            password_confirmation,
        } = fields;
        form.components((
            Callout::new(lang::get!("Write for us"))
                .description(lang::get!(
                    "Once you verify your email address, an editor adds you to the publications you write for."
                ))
                .status(Status::Info),
            name.helper_text(lang::get!("Printed under your articles.")),
            // An address opens one account, whatever its case.
            login
                .dehydrate_state_with(|email| match email {
                    Value::String(email) => Value::String(email.to_lowercase()),
                    other => other,
                })
                .unique_in(User::email),
            password,
            password_confirmation,
        ))
    }

    async fn register(account: NewAccount<()>, _request: &Request) -> laravel::Result<User> {
        create!(User {
            name: &account.name,
            email: &account.login,
            password: account.password.as_str(),
            role: Role::Contributor,
            locale: "vi",
        })
        .await
    }
}
