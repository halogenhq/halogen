use laravel::auth::{Auth, Authenticatable};
use laravel::cache;
use laravel::hash::Password;
use laravel::http::StatusCode;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit, TooManyAttempts};
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use crate::Panel;
use crate::PanelId;
use crate::auth::multi_factor_authentication;
use crate::auth::timebox::Timebox;
use crate::auth::{AuthSlugs, Login, LoginFields, validate};
use crate::events::{Lockout, LoggedIn, LoggedOut, LoginFailed, dispatch_security};
use crate::form::Form;
use crate::http::PanelUser;
use crate::http::handlers::{dashboard, multi_factor_challenge, registrations, social_logins};
use crate::panel::AnyPanel;
use crate::schema::PageComponent;

/// Failed attempts at one login from one IP address.
const LOGIN_LIMIT: Limit = Limit::per_minute(5);

/// How long one login from an IP address holds the address's turn at most, and how long the next
/// waits for it.
const LOGIN_TURN_SECONDS: i64 = 10;

/// Adds the login page `P`'s routes, at the panel's login slug.
pub(crate) fn routes<P: Login, I: PanelId>(route: &mut Router, slugs: &AuthSlugs) {
    let path = format!("/{}", slugs.login);
    route.get(&path, show_login::<P, I>);
    route.post(&path, login::<P, I>);
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct Credentials {
    password: Password,
    #[serde(default)]
    remember: bool,
}

/// The login page, with its form, a "Forgot password?" link when the panel has a
/// [`password_reset`](Panel::password_reset), a "Sign up" link when it has a
/// [`registration`](Panel::registration), and a button for each provider of its
/// [`social_login`](Panel::social_login) whose client the application configured.
pub(crate) async fn show_login<P: Login, I: PanelId>(panel: Inject<Panel<P::User, I>>) -> Page {
    let social_providers: Vec<_> = panel
        .auth
        .social_login
        .iter()
        .flat_map(|social| social.providers.iter())
        .filter(|provider| provider.is_configured())
        .map(|provider| provider.to_schema(&panel, social_logins::redirect_url(&panel, provider)))
        .collect();
    inertia::render(
        PageComponent::AuthLogin,
        props! {
            form => form::<P>(&panel).to_schema(),
            url => panel.login_url(),
            requestPasswordResetUrl => panel
                .auth.password_reset
                .map(|_| panel.url(&format!("/{}", panel.auth.slugs.request_password_reset))),
            registrationUrl => panel.auth.registration.map(|_| registrations::url(&panel)),
            socialProviders => social_providers,
        },
    )
    .without_ssr()
}

/// Logs the user in, `POST {panel}/login`, from the renderer's form or from the plain form that the
/// page draws before its bundle runs: the form's fields are validated, the page's
/// [`authenticate`](Login::authenticate) checks the request, then the password and the panel's access
/// rule, for the login as its field writes it, such as trimmed. Each failure counts against the
/// login's and the address's limits, and a throttled attempt is invalid input on the login field that
/// names the seconds to wait, so the form stays. A refusal is invalid input on the login field, which
/// a plain form gets back with its old input, and a success leads to the page that the user asked
/// for. A user who turned a second factor on isn't logged in yet: the session keeps their challenge,
/// which the login leads to.
///
/// The answer to an attempt that the throttle lets through comes once the panel's
/// [`timebox`](Panel::timebox) has passed since the request came in, whether the account exists, the
/// password matches or the panel denies the user, and after the address's turn is released.
pub(crate) async fn login<P: Login, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    auth: Auth<P::User>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    let timebox = Timebox::start(panel.auth.timebox);
    let login_field = <P::User as Authenticatable>::LOGIN_FIELD;
    request.load_input().await?;
    let credentials = request.parse::<Credentials>();
    let input: Map<String, Value> = request.parse()?;
    let (data, values) = validate(&form::<P>(&panel), input).await?;
    let credentials = credentials?;
    let login = values.get(login_field).and_then(Value::as_str).unwrap_or_default();

    // One bucket for the login from the address, and one for the address whatever the login, so
    // that an address can't try one password on many accounts. The address's logins take turns
    // through the check, the password and the count, so that several at once can't all pass the
    // check before the first failure counts.
    let ip = request.ip().to_string();
    let buckets = [
        (format!("halogen.login:{}|{ip}", login.to_lowercase()), LOGIN_LIMIT),
        (format!("halogen.login.ip:{ip}"), panel.auth.login_rate_limit),
    ];
    let path = panel.path.to_string();
    let request = &request;
    let checked = cache::lock(&format!("halogen.login.turn:{ip}"), LOGIN_TURN_SECONDS.seconds())?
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
                    return Err(throttled(&panel, login_field, &too_many));
                }
            }
            let refusal = match P::authenticate(data, request).await {
                Err(refusal) => refusal,
                Ok(()) => match auth.validate(login, &credentials.password).await? {
                    Some(user) if panel.access.rule.check(&user).await?.allowed() => return Ok(Ok(user)),
                    _ => InvalidInput::new()
                        .with(login_field, panel.trans("auth.login.failed", &[]))
                        .into(),
                },
            };
            for (key, limit) in &buckets {
                rate_limit::hit(key, *limit).await?;
            }
            dispatch_security(LoginFailed {
                panel: path.clone(),
                login: login.to_owned(),
                ip: ip.clone(),
            })
            .await;
            Ok(Err(refusal))
        })
        .await?;
    timebox.wait().await;
    let user = checked?;
    rate_limit::clear(&buckets[0].0).await?;

    // A user with a second factor on logs in once the challenge passes.
    if let Some(mfa) = &panel.auth.multi_factor_authentication
        && mfa.is_enabled(&user)
    {
        multi_factor_authentication::begin(request.session()?, &panel.path, &user, credentials.remember)?;
        return Ok(Redirect::to(panel.url(multi_factor_challenge::PATH)));
    }

    auth.login(&user).remember(credentials.remember).await?;
    let actor = serde_json::to_value(user.auth_id())?;
    dispatch_security(LoggedIn { panel: path, actor, ip }).await;
    Ok(Redirect::intended(dashboard::show::<P::User, I>, ()))
}

/// Logs the user out, `POST {panel}/logout`, and under a tenant `POST {panel}/{tenant}/logout`, and
/// takes them to the panel's login page, on the panel's own host: from a tenant's host under a tenant
/// domain, through a full page load.
pub(crate) async fn logout<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    auth: Auth<U>,
    Authenticated(user): Authenticated<U>,
) -> laravel::Result<Response> {
    auth.logout().await?;
    dispatch_security(LoggedOut {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
    })
    .await;
    inertia::clear_history()?;
    panel.redirect_to_own_page(panel.login_url(), StatusCode::FOUND)
}

/// The login page `P`'s form, in the request's locale.
fn form<P: Login>(panel: &AnyPanel<P::User>) -> Form<P::Data> {
    P::form(Form::new().columns(1), LoginFields::new(panel))
}

/// An attempt over a limit as invalid input on `field` that names the seconds to wait, so that the
/// login pages keep their forms rather than leaving for an error page.
pub(crate) fn throttled<U: PanelUser>(panel: &AnyPanel<U>, field: &str, too_many: &TooManyAttempts) -> laravel::Error {
    let seconds = usize::try_from(too_many.retry_after().as_millis().div_ceil(1000))
        .unwrap_or(usize::MAX)
        .max(1);
    InvalidInput::new()
        .with(field, panel.trans_choice("auth.throttled", seconds))
        .into()
}
