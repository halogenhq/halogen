//! The user's email authentication, which the profile's multi-factor section and the set-up page turn
//! on and off at `{panel}/multi-factor-authentication/email`, each with a code that
//! [`email_authentication_codes`](super::email_authentication_codes) mails, so that the address
//! is the user's. Each code counts against the challenge's 5 attempts a minute.

use laravel::prelude::*;

use crate::PanelId;
use crate::auth::multi_factor_authentication::{self as mfa, EmailManagement};
use crate::auth::{Challenge, MultiFactorAuthenticationProvider};
use crate::http::PanelUser;
use crate::http::handlers::app_authentication::invalid;
use crate::http::handlers::multi_factor_challenge::{attempt, multi_factor_authentication};
use crate::panel::AnyPanel;
use crate::{Notification, Panel, Status};

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct EmailCode {
    #[validate(required)]
    code: String,
}

/// Turns email authentication on, `POST {panel}/multi-factor-authentication/email`, with the code
/// mailed last.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(mut user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    let (provider, management) = email(&panel)?;
    if provider.is_enabled(&user) {
        return Ok(Redirect::back());
    }
    request.load_input().await?;
    let form: EmailCode = request.validate().await?;
    let session = request.session()?;
    verify(&panel, provider, &user, &session.id(), &form.code).await?;
    (management.enable)(&mut user).await?;
    // The code proved the factor, so the session doesn't meet the challenge for it.
    mfa::pass(session, &user)?;
    Notification::new(panel.trans("auth.multi_factor.email.enabled", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}

/// Turns email authentication off, `DELETE {panel}/multi-factor-authentication/email`, with the code
/// mailed last.
pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(mut user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    let (provider, _) = email(&panel)?;
    if !provider.is_enabled(&user) {
        return Ok(Redirect::back());
    }
    request.load_input().await?;
    let form: EmailCode = request.validate().await?;
    verify(&panel, provider, &user, &request.session()?.id(), &form.code).await?;
    provider.disable(&mut user).await?;
    Notification::new(panel.trans("auth.multi_factor.email.disabled", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}

/// The panel's email authentication, without which its routes answer `404`.
pub(crate) fn email<U: PanelUser>(
    panel: &AnyPanel<U>,
) -> laravel::Result<(&dyn MultiFactorAuthenticationProvider<U>, &EmailManagement<U>)> {
    let mfa = multi_factor_authentication(panel)?;
    match (mfa.provider_by_id("email"), &mfa.email) {
        (Some(provider), Some(management)) => Ok((provider, management)),
        _ => Err(laravel::abort(404)),
    }
}

/// Checks `code` against the code mailed last, after counting it against the challenge's attempts.
async fn verify<U: PanelUser>(
    panel: &AnyPanel<U>,
    provider: &dyn MultiFactorAuthenticationProvider<U>,
    user: &U,
    session: &str,
    code: &str,
) -> laravel::Result<()> {
    attempt(panel, user).await?;
    if provider
        .verify(Challenge::new(user, &panel.path, session), code)
        .await?
    {
        return Ok(());
    }
    Err(invalid(panel, "code", "auth.multi_factor.challenge.invalid"))
}
