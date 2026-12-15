// Turning it on or off takes a mailed code, so that the address is the user's.

use laravel::prelude::*;

use crate::auth::multi_factor_authentication::{self as mfa, EmailManagement};
use crate::auth::{Challenge, MultiFactorAuthenticationProvider};
use crate::http::handlers::app_authentication::invalid;
use crate::http::handlers::multi_factor_challenge::{attempt, multi_factor_authentication};
use crate::panel::AnyPanel;
use crate::{Notification, Panel, Status};
use crate::{PanelId, PanelUser};

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct EmailCode {
    #[validate(required)]
    code: String,
}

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

pub(crate) fn email<U: PanelUser>(
    panel: &AnyPanel<U>,
) -> laravel::Result<(&dyn MultiFactorAuthenticationProvider<U>, &EmailManagement<U>)> {
    let mfa = multi_factor_authentication(panel)?;
    match (mfa.provider_by_id("email"), &mfa.email) {
        (Some(provider), Some(management)) => Ok((provider, management)),
        _ => Err(laravel::abort(404)),
    }
}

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
