//! The panel's password reset, which [`Panel::password_reset`] adds: guests ask for a link by their
//! login, and the link's page sets a new password, through laravel-rust's `Passwords`, which keeps
//! the tokens.

use laravel::auth::{Passwords, ResetPasswordEmail};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::mail::{self, Address};
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::validation::{InvalidInput, Rule, Rules};
use serde_json::{Map, Value};

use crate::events::{PasswordReset, PasswordResetRequested, dispatch_security};
use crate::http::{PanelUser, throttle};
use crate::schema::PageComponent;
use crate::{Notification, Panel, Status};

/// Link requests from one IP address, as in Filament's `RequestPasswordReset`.
const REQUEST_LIMIT: Limit = Limit::per_minute(2);

/// Resets from one IP address, and for one login, as in Filament's `ResetPassword`.
const RESET_LIMIT: Limit = Limit::per_minute(2);

/// Adds the guest routes of the password reset.
pub(crate) fn routes<U>(route: &mut Router)
where
    U: PanelUser,
    for<'a> &'a U: Into<Address>,
{
    route.get("/forgot-password", show_forgot_password::<U>);
    route.post("/forgot-password", send_reset_link::<U>);
    route.get("/reset-password/{token}", show_reset_password::<U>);
    route.post("/reset-password", reset_password::<U>);
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// The form that asks for the login of the account to reset, `GET {panel}/forgot-password`.
pub async fn show_forgot_password<U: PanelUser>() -> Page {
    inertia::render(PageComponent::AuthRequestPasswordReset, props! {}).without_ssr()
}

/// Emails a link to the panel's reset page to the user who logs in as the login given, when the
/// panel's access rule lets them in, `POST {panel}/forgot-password`. An unknown login, a user whom
/// the panel denies and a second request within a minute of a link get the same answer as a link
/// sent, as Filament folds `RESET_THROTTLED` into `RESET_LINK_SENT`.
pub async fn send_reset_link<U>(
    panel: Inject<Panel<U>>,
    passwords: Passwords<U>,
    mut request: Request,
) -> laravel::Result<Redirect>
where
    U: PanelUser,
    for<'a> &'a U: Into<Address>,
{
    throttle(
        &panel,
        &format!("halogen.password_reset.request:{}", request.ip()),
        REQUEST_LIMIT,
    )
    .await?;
    request.load_input().await?;
    let input: Map<String, Value> = request.parse()?;
    let login = validated_login::<U>(&input).await?;
    dispatch_security(PasswordResetRequested {
        panel: panel.path.to_string(),
        login: login.to_owned(),
        ip: request.ip().to_string(),
    })
    .await;

    passwords
        .send_reset_link_with(login, async |user, token| {
            if !panel.access.check(&user).await?.allowed() {
                return Ok(());
            }
            let url = reset_url(&panel, &token, login);
            mail::to(&user).queue(ResetPasswordEmail { url, token }).await
        })
        .await?;

    Notification::new(panel.trans("auth.password_reset.request.sent", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}

/// The form that sets a new password, `GET {panel}/reset-password/{token}`, which the link in the
/// email opens with the login in its query string. A link that was used, replaced, sent for another
/// login or is older than 60 minutes, or whose user the panel denies, shows as expired.
pub async fn show_reset_password<U: PanelUser>(
    panel: Inject<Panel<U>>,
    passwords: Passwords<U>,
    Params(token): Params<String>,
    request: Request,
) -> laravel::Result<Page> {
    let query = request.uri().query().unwrap_or_default().as_bytes();
    let login = form_urlencoded::parse(query)
        .find(|(name, _)| name == U::LOGIN_FIELD)
        .map(|(_, login)| login.into_owned())
        .unwrap_or_default();
    let is_valid = match passwords.validate(&login, &token).await? {
        Some(user) => panel.access.check(&user).await?.allowed(),
        None => false,
    };
    Ok(inertia::render(
        PageComponent::AuthResetPassword,
        props! { token, login, isExpired => !is_valid },
    )
    .without_ssr())
}

/// Sets the new password, `POST {panel}/reset-password`, and leads to the login page. The token works
/// once, and the reset logs the user out of their other sessions. A token that doesn't work, or
/// whose user the panel denies, is an error on the login field, and the password stays.
pub async fn reset_password<U: PanelUser>(
    panel: Inject<Panel<U>>,
    passwords: Passwords<U>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    request.load_input().await?;
    let input: Map<String, Value> = request.parse()?;
    let login = input.get(U::LOGIN_FIELD).and_then(Value::as_str).unwrap_or_default();
    for key in [
        format!("halogen.password_reset.reset:{}", request.ip()),
        format!("halogen.password_reset.reset:{}", login.to_lowercase()),
    ] {
        throttle(&panel, &key, RESET_LIMIT).await?;
    }
    // Validated first, so that the passwords stay out of the input flashed back with the errors.
    let form: ResetPassword = request.validate().await?;
    let login = validated_login::<U>(&input).await?;

    let user = match passwords.validate(login, &form.token).await? {
        Some(user) if panel.access.check(&user).await?.allowed() => user,
        _ => {
            return Err(InvalidInput::new()
                .with(U::LOGIN_FIELD, panel.trans("auth.password_reset.reset.invalid", &[]))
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
fn reset_url<U: PanelUser>(panel: &Panel<U>, token: &str, login: &str) -> String {
    let query = form_urlencoded::Serializer::new(String::new())
        .append_pair(U::LOGIN_FIELD, login)
        .finish();
    panel.url(&format!("/reset-password/{token}?{query}"))
}
