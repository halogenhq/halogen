// Turning it on takes a mailed code, so that the address is the user's.

use laravel::prelude::*;
use laravel::validation::{Rule, Rules};

use crate::accounts::multi_factor_authentication::{self as mfa, EmailManagement};
use crate::accounts::{Challenge, MultiFactorAuthenticationProvider};
use crate::form::Wording;
use crate::http::handlers::app_authentication::invalid;
use crate::http::handlers::multi_factor_challenge::{attempt, factor_changed, multi_factor_authentication};
use crate::panel::AnyPanel;
use crate::{Notification, Panel, Status};
use crate::{PanelId, PanelUser};

#[laravel::input]
#[validate(authenticated, rules = Self::rules)]
pub(crate) struct EmailCode {
    code: String,
}

impl EmailCode {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        Ok(rules.field("code", [words.rule("validation.required", Rule::required())]))
    }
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
    attempt(&panel, &user).await?;
    let session_id = session.id();
    let challenge = Challenge::new(&user, &panel.path, &session_id);
    if !provider.verify(challenge, &form.code).await? {
        return Err(invalid(&panel, "code", "auth.multi_factor.challenge.invalid"));
    }
    (management.enable)(&mut user).await?;
    factor_changed(&panel, &user, &request, "email", true).await?;
    // The code proved the factor, so the session doesn't meet the challenge for it.
    mfa::pass(session, &user).await?;
    Notification::new(panel.trans("auth.multi_factor.email.enabled", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}

pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(mut user): Authenticated<U>,
    request: Request,
) -> laravel::Result<Redirect> {
    let (provider, _) = email(&panel)?;
    if !provider.is_enabled(&user) {
        return Ok(Redirect::back());
    }
    provider.disable(&mut user).await?;
    factor_changed(&panel, &user, &request, "email", false).await?;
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
