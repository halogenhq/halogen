use std::future::Future;
use std::marker::PhantomData;

use laravel::http::Request;
use laravel::routing::Router;
use laravel::validation::Rules;
use serde_json::{Map, Value};

use crate::PanelUser;
use crate::action::{Input, InputField};
use crate::form::{
    Autocomplete, Checkbox, Form, FormComponent, FormComponentSpec, FormInput, FormSpec, IntoComponents, Masked,
    Operation, TextInput,
};
use crate::panel::AnyPanel;
use crate::resource::Write;

/// The panel's login page, `{panel}/login`, which [`Panel::login`](crate::Panel::login) replaces
/// with a type of the host's, as Filament's `login(Login::class)` takes a subclass:
///
/// ```ignore
/// pub struct StaffLogin;
///
/// impl Login for StaffLogin {
///     type User = User;
///     type Data = ();
///
///     fn form(form: Form<()>, fields: LoginFields<()>) -> Form<()> {
///         form.components([Callout::new("For The Forge's staff").status(Status::Info)])
///             .components(fields)
///     }
/// }
///
/// Panel::new(AdminPolicy::view_panel).login::<StaffLogin>()
/// ```
///
/// The page renders its form, which [`form`](Self::form) builds, and the login checks the user's
/// password, throttled, then [`authenticate`](Self::authenticate), then the panel's access rule.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a login page",
    label = "no `impl halogen::accounts::Login` for this type",
    note = "implement `halogen::accounts::Login` for `{Self}` with the panel's `User` and the form's `Input`"
)]
pub trait Login: Send + Sync + 'static {
    /// The panel's user model.
    type User: PanelUser;

    /// What the form collects besides the login, the password and "Remember me", which
    /// [`authenticate`](Self::authenticate) receives: `()`, or a struct that derives
    /// [`Input`](crate::Input), whose keys the form's own fields take, such as a captcha's token.
    type Data: Input;

    /// The login form, built on `form` from the panel's `fields`, the login, the password and
    /// "Remember me", which it shows in that order unless it lays them out otherwise. A panel whose
    /// form leaves out the login or the password doesn't boot.
    fn form(form: Form<Self::Data>, fields: LoginFields<Self::Data>) -> Form<Self::Data> {
        form.components(fields)
    }

    /// Checks the request before the password, such as a captcha's token or a check of the network
    /// it comes from: an error refuses the login and counts as a failed attempt. An
    /// [`InvalidInput`](laravel::validation::InvalidInput) on a field shows by that field, and since
    /// the password isn't checked yet, the refusal tells nothing of the account.
    fn authenticate(data: Self::Data, request: &Request) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (data, request);
        async { Ok(()) }
    }
}

/// The page that asks for a link to reset a forgotten password, `{panel}/forgot-password`, which
/// [`Panel::password_reset_pages`](crate::Panel::password_reset_pages) replaces with a type of the
/// host's.
pub trait RequestPasswordReset: Send + Sync + 'static {
    /// The panel's user model.
    type User: PanelUser;

    /// What the form collects besides the email address, which [`authenticate`](Self::authenticate)
    /// receives: `()`, or a struct that derives [`Input`](crate::Input).
    type Data: Input;

    /// The form, built on `form` from the panel's `fields`, the email address, which it shows unless it
    /// lays it out otherwise.
    fn form(form: Form<Self::Data>, fields: RequestPasswordResetFields<Self::Data>) -> Form<Self::Data> {
        form.components(fields)
    }

    /// Checks the request before any account is looked up, such as a captcha's token: an error
    /// refuses it, and an [`InvalidInput`](laravel::validation::InvalidInput) on a field shows by that
    /// field. The answer to a request it lets through stays the same whether or not an account
    /// matches.
    fn authenticate(data: Self::Data, request: &Request) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (data, request);
        async { Ok(()) }
    }
}

/// The page that sets a new password through the emailed link, `{panel}/reset-password/{token}`,
/// which [`Panel::password_reset_pages`](crate::Panel::password_reset_pages) replaces with a type of
/// the host's.
pub trait ResetPassword: Send + Sync + 'static {
    /// The panel's user model.
    type User: PanelUser;

    /// What the form collects besides the email address and the new password, which
    /// [`authenticate`](Self::authenticate) receives: `()`, or a struct that derives
    /// [`Input`](crate::Input).
    type Data: Input;

    /// The form, built on `form` from the panel's `fields`: the email address, read-only, the new
    /// password and its confirmation, which it shows in that order unless it lays them out otherwise.
    fn form(form: Form<Self::Data>, fields: ResetPasswordFields<Self::Data>) -> Form<Self::Data> {
        form.components(fields)
    }

    /// Checks the request before the token: an error refuses it, and the password stays.
    fn authenticate(data: Self::Data, request: &Request) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (data, request);
        async { Ok(()) }
    }
}

/// The fields of the login form, which [`Login::form`] lays out: each is a field of the form's data
/// `D`, and may take any other method of its builder.
#[non_exhaustive]
pub struct LoginFields<D> {
    /// The user's login, such as their email address, which the panel's user type names.
    pub login: TextInput<D, String>,
    /// The password, which the panel lets the user reveal unless
    /// [`without_revealable_passwords`](crate::Panel::without_revealable_passwords).
    pub password: TextInput<D, String, Masked>,
    /// "Remember me", which keeps the user logged in after the browser closes. A panel with an
    /// [`idle_timeout`](crate::Panel::idle_timeout) hides it.
    pub remember: Checkbox<D>,
}

impl<D> std::fmt::Debug for LoginFields<D> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("LoginFields").finish_non_exhaustive()
    }
}

impl<D: 'static> LoginFields<D> {
    pub(crate) fn new<U: PanelUser>(panel: &AnyPanel<U>) -> Self {
        Self {
            login: login_input(panel).autofocus(),
            password: password_input(panel, "password", panel.trans("auth.login.fields.password", &[]))
                .autocomplete(Autocomplete::CurrentPassword),
            remember: Checkbox::new(InputField::<D, bool>::new("remember"))
                .label(panel.trans("auth.login.fields.remember", &[])),
        }
    }
}

impl<D: 'static> IntoComponents<dyn FormComponent<D>> for LoginFields<D> {
    fn into_components(self) -> Vec<Box<dyn FormComponentSpec>> {
        IntoComponents::<dyn FormComponent<D>>::into_components((self.login, self.password, self.remember))
    }
}

/// The fields of the form that asks for a reset link, which [`RequestPasswordReset::form`] lays out.
#[non_exhaustive]
pub struct RequestPasswordResetFields<D> {
    /// The email address of the account whose password to reset, whatever the panel's users log in with.
    pub email: TextInput<D, String>,
}

impl<D> std::fmt::Debug for RequestPasswordResetFields<D> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RequestPasswordResetFields")
            .finish_non_exhaustive()
    }
}

impl<D: 'static> RequestPasswordResetFields<D> {
    pub(crate) fn new<U: PanelUser>(panel: &AnyPanel<U>) -> Self {
        Self {
            email: email_input(panel).email().required().autofocus(),
        }
    }
}

impl<D: 'static> IntoComponents<dyn FormComponent<D>> for RequestPasswordResetFields<D> {
    fn into_components(self) -> Vec<Box<dyn FormComponentSpec>> {
        IntoComponents::<dyn FormComponent<D>>::into_components((self.email,))
    }
}

/// The fields of the form that sets a new password, which [`ResetPassword::form`] lays out.
#[non_exhaustive]
pub struct ResetPasswordFields<D> {
    /// The email address that the link was sent to, read-only, from the link.
    pub email: TextInput<D, String>,
    /// The new password.
    pub password: TextInput<D, String, Masked>,
    /// The new password again.
    pub password_confirmation: TextInput<D, String, Masked>,
}

impl<D> std::fmt::Debug for ResetPasswordFields<D> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ResetPasswordFields").finish_non_exhaustive()
    }
}

impl<D: 'static> ResetPasswordFields<D> {
    pub(crate) fn new<U: PanelUser>(panel: &AnyPanel<U>) -> Self {
        let password =
            |name, key| password_input(panel, name, panel.trans(key, &[])).autocomplete(Autocomplete::NewPassword);
        Self {
            email: email_input(panel).email().read_only(),
            password: password("password", "auth.password_reset.reset.fields.password").autofocus(),
            password_confirmation: password(
                "password_confirmation",
                "auth.password_reset.reset.fields.password_confirmation",
            ),
        }
    }
}

impl<D: 'static> IntoComponents<dyn FormComponent<D>> for ResetPasswordFields<D> {
    fn into_components(self) -> Vec<Box<dyn FormComponentSpec>> {
        IntoComponents::<dyn FormComponent<D>>::into_components((self.email, self.password, self.password_confirmation))
    }
}

/// The panel's own login page, which a panel has unless [`Panel::login`](crate::Panel::login) sets
/// another.
pub struct PanelLogin<U>(PhantomData<fn() -> U>);

impl<U> std::fmt::Debug for PanelLogin<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("PanelLogin").finish_non_exhaustive()
    }
}

impl<U: PanelUser> Login for PanelLogin<U> {
    type User = U;
    type Data = ();
}

/// The panel's own page that asks for a reset link.
pub struct PanelRequestPasswordReset<U>(PhantomData<fn() -> U>);

impl<U> std::fmt::Debug for PanelRequestPasswordReset<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PanelRequestPasswordReset")
            .finish_non_exhaustive()
    }
}

impl<U: PanelUser> RequestPasswordReset for PanelRequestPasswordReset<U> {
    type User = U;
    type Data = ();
}

/// The panel's own page that sets a new password.
pub struct PanelResetPassword<U>(PhantomData<fn() -> U>);

impl<U> std::fmt::Debug for PanelResetPassword<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("PanelResetPassword").finish_non_exhaustive()
    }
}

impl<U: PanelUser> ResetPassword for PanelResetPassword<U> {
    type User = U;
    type Data = ();
}

// Laravel finds the user of a password reset by their address, whatever they log in with.
pub(crate) const EMAIL: &str = "email";

pub(crate) const LOGIN_PATH: &str = "/login";
pub(crate) const REQUEST_PASSWORD_RESET_PATH: &str = "/forgot-password";
pub(crate) const RESET_PASSWORD_PATH: &str = "/reset-password";
pub(crate) const REGISTRATION_PATH: &str = "/register";

pub(crate) type AuthRoutes = fn(&mut Router);

pub(crate) fn login_form<P: Login>(panel: &AnyPanel<P::User>) -> FormSpec {
    P::form(Form::new().columns(1), LoginFields::new(panel)).into()
}

pub(crate) fn request_password_reset_form<Q: RequestPasswordReset>(panel: &AnyPanel<Q::User>) -> FormSpec {
    Q::form(Form::new().columns(1), RequestPasswordResetFields::new(panel)).into()
}

pub(crate) fn reset_password_form<R: ResetPassword>(panel: &AnyPanel<R::User>) -> FormSpec {
    R::form(Form::new().columns(1), ResetPasswordFields::new(panel)).into()
}

pub(crate) async fn validate<D: Input>(form: &FormSpec, write: Write) -> laravel::Result<(D, Map<String, Value>)> {
    if let Some(field) = form.fields().find(|field| field.is_unique() && !field.has_unique_in()) {
        return Err(laravel::Error::msg(format!(
            "the login pages can't check `{}` as unique: name the column to check with `unique_in`",
            field.name()
        )));
    }
    // A guest's input is no record yet, so a `unique_in` check ignores none.
    let unique = crate::page::unique_in(form, None);
    let validated = FormInput::validate(form, Operation::Create, &(), write, None, Rules::new(), &[], unique).await?;
    let values = validated.into_values();
    Ok((D::decode(values.clone())?, values))
}

pub(super) fn login_label<U: PanelUser>(panel: &AnyPanel<U>) -> String {
    match U::LOGIN_FIELD {
        EMAIL => panel.trans("auth.login.fields.email", &[]),
        field => {
            let words = field.replace('_', " ");
            let mut chars = words.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().chain(chars).collect())
                .unwrap_or_default()
        }
    }
}

pub(super) fn login_input<U: PanelUser, D: 'static>(panel: &AnyPanel<U>) -> TextInput<D, String> {
    let input = TextInput::new(InputField::<D, String>::new(U::LOGIN_FIELD))
        .label(login_label(panel))
        .autocomplete(Autocomplete::Username)
        .required();
    match U::LOGIN_FIELD {
        EMAIL => input.email(),
        _ => input,
    }
}

// A password manager fills the address as the login in a panel whose users log in with it.
fn email_input<U: PanelUser, D: 'static>(panel: &AnyPanel<U>) -> TextInput<D, String> {
    TextInput::new(InputField::<D, String>::new(EMAIL))
        .label(panel.trans("auth.login.fields.email", &[]))
        .autocomplete(match U::LOGIN_FIELD {
            EMAIL => Autocomplete::Username,
            _ => Autocomplete::Email,
        })
}

pub(super) fn password_input<U: PanelUser, D: 'static>(
    panel: &AnyPanel<U>,
    name: &'static str,
    label: String,
) -> TextInput<D, String, Masked> {
    let input = TextInput::new(InputField::<D, String>::new(name))
        .password()
        .label(label)
        .required();
    if panel.auth.revealable_passwords {
        input.revealable()
    } else {
        input
    }
}
