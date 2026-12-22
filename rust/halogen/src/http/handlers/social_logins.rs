use laravel::auth::{Auth, social};
use laravel::config::social::Credentials;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};

use crate::accounts::social::Provider;
use crate::accounts::{HasSocialLogin, confirmation, multi_factor_authentication};
use crate::events::{LoggedIn, LoginFailure, dispatch_security};
use crate::http::handlers::auth::Attempt;
use crate::http::handlers::{dashboard, multi_factor_challenge};
use crate::panel::AnyPanel;
use crate::{Notification, Panel, Status};
use crate::{PanelId, PanelUser};

const LOGIN_LIMIT: Limit = Limit::per_minute(5);

pub(crate) fn routes<U: HasSocialLogin, I: PanelId>(route: &mut Router) {
    route.get("/auth/{provider}/redirect", redirect::<U, I>);
    route.get("/auth/{provider}/callback", callback::<U, I>);
}

pub(crate) async fn redirect<U: HasSocialLogin, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Params(provider): Params<String>,
) -> laravel::Result<Redirect> {
    let provider = offered(&panel, &provider)?;
    login_with(&panel, provider)
        .scopes(provider.scopes.iter().cloned())
        .redirect()
}

pub(crate) async fn callback<U: HasSocialLogin, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    auth: Auth<U>,
    Params(provider): Params<String>,
    request: Request,
) -> laravel::Result<Redirect> {
    let provider = offered(&panel, &provider)?;
    let login = panel.login_url();
    let profile = match login_with(&panel, provider).user().await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => {
            notify(&panel, "auth.social.cancelled")?;
            return Ok(Redirect::to(login));
        }
        Err(error) => return Err(error.into()),
    };
    let account = format!("{}:{}", profile.provider, profile.id);
    let attempt = Attempt {
        panel: &panel.path,
        login: &account,
        ip: request.ip(),
    };
    let network = request.ip_network();
    let buckets = [
        (format!("halogen.login:{account}|{network}"), LOGIN_LIMIT),
        (format!("halogen.login.ip:{network}"), panel.auth.login_rate_limit),
    ];
    for (key, limit) in &buckets {
        if let Err(too_many) = rate_limit::check(key, *limit).await? {
            attempt.lock_out(&too_many).await;
            notify(&panel, "auth.social.throttled")?;
            return Ok(Redirect::to(login));
        }
    }
    attempt.begin(false).await;
    let user = match U::find_for_social_login(&profile).await? {
        Some(user) if panel.access.rule.check(&user).await?.allowed() => user,
        denied => {
            for (key, limit) in &buckets {
                rate_limit::hit(key, *limit).await?;
            }
            let reason = LoginFailure::of(denied.as_ref());
            attempt.fail(denied, reason).await;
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
    confirmation::record_login(request.session()?, &user)?;
    dispatch_security(LoggedIn {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
        ip: request.ip().to_string(),
        remembered: false,
    })
    .await;
    Ok(Redirect::intended(dashboard::show::<U, I>, ()))
}

fn offered<'a, U: PanelUser>(panel: &'a AnyPanel<U>, name: &str) -> laravel::Result<&'a Provider> {
    panel
        .auth
        .social_login
        .as_ref()
        .and_then(|social| social.providers.iter().find(|provider| provider.name() == name))
        .ok_or_else(|| laravel::abort(404))
}

// The panel names its own callback, so that each panel may offer the same provider. Without a client, Laravel answers
// with a `404` and logs the variables to set.
fn login_with<U: PanelUser>(panel: &AnyPanel<U>, provider: &Provider) -> social::PendingRedirect {
    let login = social::provider(provider.name().to_owned());
    match laravel::config().social.client(provider.name()) {
        Some(client) => login.client(Credentials {
            redirect: Some(panel.url(&format!("/auth/{}/callback", provider.name()))),
            ..client.clone()
        }),
        None => login,
    }
}

fn notify<U: PanelUser>(panel: &AnyPanel<U>, key: &str) -> laravel::Result<()> {
    Notification::new(panel.trans(key, &[])).status(Status::Danger).send()
}

pub(crate) fn redirect_url<U: PanelUser>(panel: &AnyPanel<U>, provider: &Provider) -> String {
    panel.url(&format!("/auth/{}/redirect", provider.name()))
}
