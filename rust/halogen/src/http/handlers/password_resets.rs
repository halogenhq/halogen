//! The panel's password reset, which [`Panel::password_reset`] adds: guests ask for a link by their
//! login, and the link's page sets a new password, through laravel-rust's `Passwords`, which keeps
//! the tokens.

use laravel::auth::{Authenticatable, Passwords, ResetPasswordEmail};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::mail::{self, Address};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, Rule, Rules};
use serde_json::{Map, Value};

use crate::PanelId;
use crate::auth::timebox::Timebox;
use crate::auth::{
    AuthSlugs, RequestPasswordReset, RequestPasswordResetFields, ResetPassword, ResetPasswordFields, validate,
};
use crate::events::{PasswordReset, PasswordResetRequested, dispatch_security};
use crate::form::Form;
use crate::http::PanelUser;
use crate::http::handlers::auth::throttled;
use crate::panel::AnyPanel;
use crate::schema::PageComponent;
use crate::{Notification, Panel, Status};

/// Link requests from one IP address, as in Filament's `RequestPasswordReset`.
const REQUEST_LIMIT: Limit = Limit::per_minute(2);

/// Resets from one IP address, and for one login, as in Filament's `ResetPassword`.
const RESET_LIMIT: Limit = Limit::per_minute(2);

/// Adds the guest routes of the password reset's pages `Q` and `R`, at the panel's slugs.
pub(crate) fn routes<Q, R, I: PanelId>(route: &mut Router, slugs: &AuthSlugs)
where
    Q: RequestPasswordReset,
    R: ResetPassword<User = Q::User>,
    for<'a> &'a Q::User: Into<Address>,
{
    let request = format!("/{}", slugs.request_password_reset);
    let reset = format!("/{}", slugs.reset_password);
    route.get(&request, show_forgot_password::<Q, I>);
    route.post(&request, send_reset_link::<Q, I>);
    route.get(&format!("{reset}/{{token}}"), show_reset_password::<R, I>);
    route.post(&reset, reset_password::<R, I>);
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct NewPassword {
    #[validate(required)]
    token: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// The form that asks for the login of the account to reset, `GET {panel}/forgot-password`.
pub(crate) async fn show_forgot_password<Q: RequestPasswordReset, I: PanelId>(
    panel: Inject<Panel<Q::User, I>>,
) -> Page {
    inertia::render(
        PageComponent::AuthRequestPasswordReset,
        props! {
            form => request_form::<Q>(&panel).to_schema(),
            url => request_url(&panel),
            loginUrl => panel.login_url(),
        },
    )
    .without_ssr()
}

/// Emails a link to the panel's reset page to the user who logs in as the login given, when the
/// panel's access rule lets them in, `POST {panel}/forgot-password`. An unknown login, a user whom
/// the panel denies, a second request within a minute of a link and an email that fails to queue get
/// the same answer as a link sent, as Filament folds `RESET_THROTTLED` into `RESET_LINK_SENT`; the
/// failure is reported. The answer, invalid input included, comes once the panel's
/// [`timebox`](Panel::timebox) has passed since the request came in, so that its time tells nothing
/// either. Over the address's limit, the login field names the seconds to wait, at once.
pub(crate) async fn send_reset_link<Q, I: PanelId>(
    panel: Inject<Panel<Q::User, I>>,
    passwords: Passwords<Q::User>,
    mut request: Request,
) -> laravel::Result<Redirect>
where
    Q: RequestPasswordReset,
    for<'a> &'a Q::User: Into<Address>,
{
    let timebox = Timebox::start(panel.auth.timebox);
    let field = <Q::User as Authenticatable>::LOGIN_FIELD;
    let key = format!("halogen.password_reset.request:{}", request.ip());
    if let Err(too_many) = rate_limit::attempt(&key, REQUEST_LIMIT).await? {
        return Err(throttled(&panel, field, &too_many));
    }
    let requested = request_link::<Q>(&panel, &passwords, &mut request).await;
    timebox.wait().await;
    requested?;

    Notification::new(panel.trans("auth.password_reset.request.sent", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}

/// Validates the request for a link and sends it, when the login finds a user whom the panel lets
/// in.
async fn request_link<Q>(
    panel: &AnyPanel<Q::User>,
    passwords: &Passwords<Q::User>,
    request: &mut Request,
) -> laravel::Result<()>
where
    Q: RequestPasswordReset,
    for<'a> &'a Q::User: Into<Address>,
{
    request.load_input().await?;
    let input: Map<String, Value> = request.parse()?;
    let (data, values) = validate(&request_form::<Q>(panel), input).await?;
    let login = validated_login::<Q::User>(&values).await?;
    Q::authenticate(data, request).await?;
    dispatch_security(PasswordResetRequested {
        panel: panel.path.to_string(),
        login: login.to_owned(),
        ip: request.ip().to_string(),
    })
    .await;

    let sent = passwords
        .send_reset_link_with(login, async |user, token| {
            if !panel.access.rule.check(&user).await?.allowed() {
                return Ok(());
            }
            let url = reset_url(panel, &token, login);
            mail::to(&user).queue(ResetPasswordEmail { url, token }).await
        })
        .await;
    if let Err(error) = sent {
        laravel::report(error);
    }
    Ok(())
}

/// The form that sets a new password, `GET {panel}/reset-password/{token}`, which the link in the
/// email opens with the login in its query string. A link that was used, replaced, sent for another
/// login or is older than 60 minutes, or whose user the panel denies, shows as expired.
pub(crate) async fn show_reset_password<R: ResetPassword, I: PanelId>(
    panel: Inject<Panel<R::User, I>>,
    passwords: Passwords<R::User>,
    Params(token): Params<String>,
    request: Request,
) -> laravel::Result<Page> {
    let field = <R::User as Authenticatable>::LOGIN_FIELD;
    let query = request.uri().query().unwrap_or_default().as_bytes();
    let login = form_urlencoded::parse(query)
        .find(|(name, _)| name == field)
        .map(|(_, login)| login.into_owned())
        .unwrap_or_default();
    let is_valid = match passwords.validate(&login, &token).await? {
        Some(user) => panel.access.rule.check(&user).await?.allowed(),
        None => false,
    };
    Ok(inertia::render(
        PageComponent::AuthResetPassword,
        props! {
            form => reset_form::<R>(&panel).to_schema(),
            url => panel.url(&format!("/{}", panel.auth.slugs.reset_password)),
            token,
            login,
            isExpired => !is_valid,
            requestPasswordResetUrl => request_url(&panel),
        },
    )
    .without_ssr())
}

/// Sets the new password, `POST {panel}/reset-password`, and leads to the login page. The token works
/// once, and the reset logs the user out of their other sessions. A token that doesn't work, or
/// whose user the panel denies, is an error on the login field, and the password stays. Over the
/// limit of the address or of the login, the login field names the seconds to wait.
pub(crate) async fn reset_password<R: ResetPassword, I: PanelId>(
    panel: Inject<Panel<R::User, I>>,
    passwords: Passwords<R::User>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    let field = <R::User as Authenticatable>::LOGIN_FIELD;
    request.load_input().await?;
    let input: Map<String, Value> = request.parse()?;
    let login = input.get(field).and_then(Value::as_str).unwrap_or_default();
    for key in [
        format!("halogen.password_reset.reset:{}", request.ip()),
        format!("halogen.password_reset.reset:{}", login.to_lowercase()),
    ] {
        if let Err(too_many) = rate_limit::attempt(&key, RESET_LIMIT).await? {
            return Err(throttled(&panel, field, &too_many));
        }
    }
    // Validated first, so that the passwords stay out of the input flashed back with the errors.
    let form: NewPassword = request.validate().await?;
    // The login is read-only, so the form keeps none: it is the link's, as the token was made for it.
    let (data, _) = validate(&reset_form::<R>(&panel), input.clone()).await?;
    let login = validated_login::<R::User>(&input).await?;
    R::authenticate(data, &request).await?;

    let user = match passwords.validate(login, &form.token).await? {
        Some(user) if panel.access.rule.check(&user).await?.allowed() => user,
        _ => {
            return Err(InvalidInput::new()
                .with(field, panel.trans("auth.password_reset.reset.invalid", &[]))
                .into());
        }
    };
    passwords.reset(login, &form.token, &form.password).await?;
    dispatch_security(PasswordReset {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
        ip: request.ip().to_string(),
    })
    .await;

    Notification::new(panel.trans("auth.password_reset.reset.done", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::to(panel.login_url()))
}

/// The form of the page `Q` that asks for a link, in the request's locale.
fn request_form<Q: RequestPasswordReset>(panel: &AnyPanel<Q::User>) -> Form<Q::Data> {
    Q::form(Form::new().columns(1), RequestPasswordResetFields::new(panel))
}

/// The form of the page `R` that sets a new password, in the request's locale.
fn reset_form<R: ResetPassword>(panel: &AnyPanel<R::User>) -> Form<R::Data> {
    R::form(Form::new().columns(1), ResetPasswordFields::new(panel))
}

/// The page that asks for a link.
fn request_url<U: PanelUser>(panel: &AnyPanel<U>) -> String {
    panel.url(&format!("/{}", panel.auth.slugs.request_password_reset))
}

/// The login field of `input`, by which `Passwords` finds the user.
async fn validated_login<U: PanelUser>(input: &Map<String, Value>) -> laravel::Result<&str> {
    Rules::new()
        .field(U::LOGIN_FIELD, [Rule::required(), Rule::string()])
        .validate(input)
        .await?;
    Ok(input.get(U::LOGIN_FIELD).and_then(Value::as_str).unwrap_or_default())
}

/// The panel's reset page for `token`, with `login` in its query string exactly as the token was
/// made for it.
fn reset_url<U: PanelUser>(panel: &AnyPanel<U>, token: &str, login: &str) -> String {
    let query = form_urlencoded::Serializer::new(String::new())
        .append_pair(U::LOGIN_FIELD, login)
        .finish();
    panel.url(&format!("/{}/{token}?{query}", panel.auth.slugs.reset_password))
}
