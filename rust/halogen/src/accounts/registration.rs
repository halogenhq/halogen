use std::future::Future;

use laravel::hash::Password;
use laravel::http::Request;

use super::pages::{login_input, password_input};
use crate::PanelUser;
use crate::action::{Input, InputField};
use crate::form::{Autocomplete, Form, FormComponent, FormComponentSpec, FormSpec, IntoComponents, Masked, TextInput};
use crate::panel::AnyPanel;

/// The panel's registration page, `{panel}/register`, which
/// [`Panel::registration`](crate::Panel::registration) adds, as Filament's `registration(Register::class)`.
/// `make:halogen-page Register --registration` writes one:
///
/// ```ignore
/// pub struct Register;
///
/// impl Registration for Register {
///     type User = User;
///     type Data = ();
///
///     async fn register(account: NewAccount<()>, _request: &Request) -> laravel::Result<User> {
///         let input = Map::from_iter([("email".to_owned(), Value::from(account.login.as_str()))]);
///         Rules::new().field("email", [Rule::unique(User::email)]).validate(&input).await?;
///         create!(User { name: &account.name, email: &account.login, password: &account.password }).await
///     }
/// }
///
/// Panel::new(AdminPolicy::view_panel).registration::<Register>().email_verification()
/// ```
///
/// The page renders its form, which [`form`](Self::form) builds, and the sign-up validates it,
/// throttled, then hands the account to [`register`](Self::register), logs the new user in and, with
/// the panel's [`email_verification`](crate::Panel::email_verification), sends them a link and keeps
/// them on the prompt until they open it.
pub trait Registration: Send + Sync + 'static {
    /// The panel's user model.
    type User: PanelUser;

    /// What the form collects besides the name, the login and the password, which
    /// [`register`](Self::register) receives: `()`, or a struct that derives [`Input`](crate::Input),
    /// whose keys the form's own fields take, such as accepting the terms.
    type Data: Input;

    /// The sign-up form, built on `form` from the panel's `fields`: the name, the login, the password
    /// and its confirmation, which it shows in that order unless it lays them out otherwise. A panel
    /// whose form leaves out any of them but the name doesn't boot.
    fn form(form: Form<Self::Data>, fields: RegistrationFields<Self::Data>) -> Form<Self::Data> {
        form.components(fields)
    }

    /// Creates the user from the validated `account`, such as with `create!(User { .. })`. The guest
    /// form can't check a `unique` rule, which needs a table, so `register` checks the login's
    /// uniqueness itself; an [`InvalidInput`](laravel::validation::InvalidInput) on a field shows by
    /// that field, and the form stays.
    fn register(
        account: NewAccount<Self::Data>,
        request: &Request,
    ) -> impl Future<Output = laravel::Result<Self::User>> + Send;
}

/// What a guest signed up with, which [`Registration::register`] creates the user from.
#[derive(Debug)]
#[non_exhaustive]
pub struct NewAccount<D> {
    /// The name they gave.
    pub name: String,
    /// Their login, such as their email address, as its field writes it, such as trimmed.
    pub login: String,
    /// Their password, which the form checked against its confirmation and the password rules.
    pub password: Password,
    /// What the page's own fields collected.
    pub data: D,
}

/// The fields of the sign-up form, which [`Registration::form`] lays out: each is a field of the
/// form's data `D`, and may take any other method of its builder.
#[non_exhaustive]
pub struct RegistrationFields<D> {
    /// The user's name.
    pub name: TextInput<D, String>,
    /// The user's login, such as their email address, which the panel's user type names.
    pub login: TextInput<D, String>,
    /// The password.
    pub password: TextInput<D, String, Masked>,
    /// The password again.
    pub password_confirmation: TextInput<D, String, Masked>,
}

impl<D> std::fmt::Debug for RegistrationFields<D> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("RegistrationFields").finish_non_exhaustive()
    }
}

impl<D: 'static> RegistrationFields<D> {
    pub(crate) fn new<U: PanelUser>(panel: &AnyPanel<U>) -> Self {
        let password =
            |name, key| password_input(panel, name, panel.trans(key, &[])).autocomplete(Autocomplete::NewPassword);
        Self {
            name: TextInput::new(InputField::<D, String>::new(NAME))
                .label(panel.trans("auth.registration.fields.name", &[]))
                .autocomplete(Autocomplete::Name)
                .required()
                .max_length(255)
                .autofocus(),
            login: login_input(panel).max_length(255),
            password: password("password", "auth.registration.fields.password"),
            password_confirmation: password(
                "password_confirmation",
                "auth.registration.fields.password_confirmation",
            ),
        }
    }
}

impl<D: 'static> IntoComponents<dyn FormComponent<D>> for RegistrationFields<D> {
    fn into_components(self) -> Vec<Box<dyn FormComponentSpec>> {
        IntoComponents::<dyn FormComponent<D>>::into_components((
            self.name,
            self.login,
            self.password,
            self.password_confirmation,
        ))
    }
}

pub(crate) const NAME: &str = "name";

pub(crate) fn registration_form<P: Registration>(panel: &AnyPanel<P::User>) -> FormSpec {
    P::form(Form::new().columns(1), RegistrationFields::new(panel)).into()
}
