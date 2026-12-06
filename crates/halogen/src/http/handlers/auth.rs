use laravel::auth::Auth;
use laravel::cache;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, Rule, Rules};
use serde_json::{Map, Value};

use crate::Panel;
use crate::events::{Lockout, LoggedIn, LoggedOut, LoginFailed, dispatch_security};
use crate::http::PanelUser;
use crate::http::handlers::dashboard;
use crate::schema::PageComponent;

/// Failed attempts at one login from one IP address.
const LOGIN_LIMIT: Limit = Limit::per_minute(5);

/// How long one login from an IP address holds the address's turn at most, and how long the next
/// waits for it.
const LOGIN_TURN_SECONDS: i64 = 10;

#[laravel::input]
#[validate(anyone)]
pub struct Credentials {
    password: Password,
    #[serde(default)]
    remember: bool,
}

/// The login page, with a "Forgot password?" link when the panel has a
/// [`password_reset`](Panel::password_reset).
pub async fn show_login<U: PanelUser>(panel: Inject<Panel<U>>) -> Page {
    inertia::render(
        PageComponent::AuthLogin,
        props! { canResetPassword => panel.password_reset.is_some() },
    )
    .without_ssr()
}

pub async fn login<U: PanelUser>(
    panel: Inject<Panel<U>>,
    auth: Auth<U>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    request.load_input().await?;
    let credentials = request.parse::<Credentials>();
    let input: Map<String, Value> = request.parse()?;
    Rules::new()
        .field(U::LOGIN_FIELD, [Rule::required(), Rule::string()])
        .field("password", [Rule::required(), Rule::string()])
        .validate(&input)
        .await?;
    let credentials = credentials?;
    let login = input.get(U::LOGIN_FIELD).and_then(Value::as_str).unwrap_or_default();

    // One bucket for the login from the address, and one for the address whatever the login, so
    // that an address can't try one password on many accounts. The address's logins take turns
    // through the check, the password and the count, so that several at once can't all pass the
    // check before the first failure counts.
    let ip = request.ip().to_string();
    let buckets = [
        (format!("halogen.login:{}|{ip}", login.to_lowercase()), LOGIN_LIMIT),
        (format!("halogen.login.ip:{ip}"), panel.login_rate_limit),
    ];
    let path = panel.path.to_string();
    let user = cache::lock(&format!("halogen.login.turn:{ip}"), LOGIN_TURN_SECONDS.seconds())?
        .block(LOGIN_TURN_SECONDS.seconds())
        .get(async || {
            for (key, limit) in &buckets {
                if let Err(too_many) = rate_limit::check(key, *limit).await? {
                    dispatch_security(Lockout {
                        panel: path.clone(),
                        login: login.to_owned(),
                        ip: ip.clone(),
                    })
                    .await;
                    return Err(too_many.into());
                }
            }
            match auth.validate(login, &credentials.password).await? {
                Some(user) if panel.access.check(&user).await?.allowed() => Ok(user),
                _ => {
                    for (key, limit) in &buckets {
                        rate_limit::hit(key, *limit).await?;
                    }
                    dispatch_security(LoginFailed {
                        panel: path.clone(),
                        login: login.to_owned(),
                        ip: ip.clone(),
                    })
                    .await;
                    Err(InvalidInput::new()
                        .with(U::LOGIN_FIELD, panel.trans("auth.login.failed", &[]))
                        .into())
                }
            }
        })
        .await?;
    rate_limit::clear(&buckets[0].0).await?;

    auth.login(&user).remember(credentials.remember).await?;
    let actor = serde_json::to_value(user.auth_id())?;
    dispatch_security(LoggedIn { panel: path, actor, ip }).await;
    Ok(Redirect::intended(dashboard::show::<U>, ()))
}

pub async fn logout<U: PanelUser>(
    panel: Inject<Panel<U>>,
    auth: Auth<U>,
    Authenticated(user): Authenticated<U>,
) -> laravel::Result<Redirect> {
    auth.logout().await?;
    dispatch_security(LoggedOut {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
    })
    .await;
    inertia::clear_history()?;
    Ok(Redirect::to(panel.login_url()))
}
