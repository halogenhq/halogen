//! The panel's social login, which [`Panel::social_login`] adds: `{panel}/auth/{provider}/redirect`
//! sends a guest to the provider through `laravel::auth::social`, and its callback logs in the user
//! whom the host's [`HasSocialLogin`] links to the profile that came back.

use laravel::auth::{Auth, social};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};

use crate::PanelId;
use crate::auth::HasSocialLogin;
use crate::auth::multi_factor_authentication;
use crate::auth::social::Provider;
use crate::events::{Lockout, LoggedIn, LoginFailed, dispatch_security};
use crate::http::PanelUser;
use crate::http::handlers::{dashboard, multi_factor_challenge};
use crate::panel::AnyPanel;
use crate::{Notification, Panel, Status};

/// Failed logins through one provider's account, from one IP address.
const LOGIN_LIMIT: Limit = Limit::per_minute(5);

/// The guest routes of the social login.
pub(crate) fn routes<U: HasSocialLogin, I: PanelId>(route: &mut Router) {
    route.get("/auth/{provider}/redirect", redirect::<U, I>);
    route.get("/auth/{provider}/callback", callback::<U, I>);
}

/// Sends the guest to the provider, `GET {panel}/auth/{provider}/redirect`, with the provider's
/// scopes. A provider that the panel doesn't offer, or whose client isn't configured, is a `404`.
pub(crate) async fn redirect<U: HasSocialLogin, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Params(provider): Params<String>,
) -> laravel::Result<Redirect> {
    let provider = offered(&panel, &provider)?;
    social::provider(provider.name().to_owned())
        .scopes(provider.scopes.iter().cloned())
        .redirect()
}

/// Logs in the user whom the provider's profile links to, `GET {panel}/auth/{provider}/callback`:
/// the host's [`find_for_social_login`](HasSocialLogin::find_for_social_login) finds them, then the
/// panel's access rule checks them, and a user with a second factor on meets the challenge first. A
/// cancelled login, a profile that no user links to and a user whom the panel denies go back to the
/// login page with a toast; each refusal counts against the provider's account and the address, as a
/// failed password does.
pub(crate) async fn callback<U: HasSocialLogin, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    auth: Auth<U>,
    Params(provider): Params<String>,
    request: Request,
) -> laravel::Result<Redirect> {
    let provider = offered(&panel, &provider)?;
    let login = panel.login_url();
    let profile = match social::user(provider.name().to_owned()).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => {
            notify(&panel, "auth.social.cancelled")?;
            return Ok(Redirect::to(login));
        }
        Err(error) => return Err(error.into()),
    };
    let ip = request.ip().to_string();
    let account = format!("{}:{}", profile.provider, profile.id);
    let path = panel.path.to_string();
    let buckets = [
        (format!("halogen.login:{account}|{ip}"), LOGIN_LIMIT),
        (format!("halogen.login.ip:{ip}"), panel.auth.login_rate_limit),
    ];
    for (key, limit) in &buckets {
        if rate_limit::check(key, *limit).await?.is_err() {
            dispatch_security(Lockout {
                panel: path.clone(),
                login: account.clone(),
                ip: ip.clone(),
            })
            .await;
            notify(&panel, "auth.social.throttled")?;
            return Ok(Redirect::to(login));
        }
    }
    let user = match U::find_for_social_login(&profile).await? {
        Some(user) if panel.access.rule.check(&user).await?.allowed() => user,
        _ => {
            for (key, limit) in &buckets {
                rate_limit::hit(key, *limit).await?;
            }
            dispatch_security(LoginFailed {
                panel: path,
                login: account,
                ip,
            })
            .await;
            notify(&panel, "auth.social.failed")?;
            return Ok(Redirect::to(login));
        }
    };
    rate_limit::clear(&buckets[0].0).await?;

    if let Some(mfa) = &panel.auth.multi_factor_authentication
        && mfa.is_enabled(&user)
    {
        multi_factor_authentication::begin(request.session()?, &panel.path, &user, false)?;
        return Ok(Redirect::to(panel.url(multi_factor_challenge::PATH)));
    }
    auth.login(&user).await?;
    dispatch_security(LoggedIn {
        panel: path,
        actor: serde_json::to_value(user.auth_id())?,
        ip,
    })
    .await;
    Ok(Redirect::intended(dashboard::show::<U, I>, ()))
}

/// The provider named `name` that the panel offers, configured, or a `404`.
fn offered<'a, U: PanelUser>(panel: &'a AnyPanel<U>, name: &str) -> laravel::Result<&'a Provider> {
    panel
        .auth
        .social_login
        .as_ref()
        .and_then(|social| social.providers.iter().find(|provider| provider.name() == name))
        .ok_or_else(|| laravel::abort(404))
}

/// Shows the danger toast of `key` on the login page.
fn notify<U: PanelUser>(panel: &AnyPanel<U>, key: &str) -> laravel::Result<()> {
    Notification::new(panel.trans(key, &[])).status(Status::Danger).send()
}

/// The URL of the button of `provider`.
pub(crate) fn redirect_url<U: PanelUser>(panel: &AnyPanel<U>, provider: &Provider) -> String {
    panel.url(&format!("/auth/{}/redirect", provider.name()))
}
