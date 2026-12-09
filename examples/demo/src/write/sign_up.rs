use halogen::Status;
use halogen::auth::{NewAccount, Registration, RegistrationFields};
use halogen::form::{Callout, Form};
use halogen::i18n::Catalog;
use halogen::json::{Map, Value};
use laravel::http::Request;
use laravel::model::create;
use laravel::validation::{DatabaseRules, Rule, Rules};

use super::Portal;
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
            Callout::new(Portal::SignUpHeading.message())
                .description(Portal::SignUpNotice.message())
                .status(Status::Info),
            name.helper_text(Portal::SignUpByline.message()),
            login,
            password,
            password_confirmation,
        ))
    }

    async fn register(account: NewAccount<()>, _request: &Request) -> laravel::Result<User> {
        let email = account.login.to_lowercase();
        let input = Map::from_iter([("email".to_owned(), Value::from(email.as_str()))]);
        Rules::new()
            .field("email", [Rule::unique(User::email)])
            .validate(&input)
            .await?;
        create!(User {
            name: &account.name,
            email: &email,
            password: account.password.as_str(),
            role: Role::Contributor,
            locale: "vi",
        })
        .await
    }
}
