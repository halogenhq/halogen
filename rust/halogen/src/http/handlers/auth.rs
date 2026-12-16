use laravel::auth::{Auth, Authenticatable};
use laravel::cache;
use laravel::hash::Password;
use laravel::http::StatusCode;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit, TooManyAttempts};
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use crate::PanelId;
use crate::auth::multi_factor_authentication;
use crate::auth::timebox::Timebox;
use crate::auth::{AuthSlugs, Login, LoginFields, login_key, validate};
use crate::events::{Lockout, LoggedIn, LoggedOut, LoginFailed, dispatch_security};
use crate::form::Form;
use crate::http::handlers::{dashboard, multi_factor_challenge, registrations, social_logins};
use crate::icon_nodes;
use crate::panel::AnyPanel;
use crate::schema::PageComponent;
use crate::{Panel, PanelUser};

const LOGIN_LIMIT: Limit = Limit::per_minute(5);

const LOGIN_TURN_SECONDS: i64 = 10;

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

pub(crate) async fn show_login<P: Login, I: PanelId>(panel: Inject<Panel<P::User, I>>) -> Page {
    let social_providers: Vec<_> = panel
        .auth
        .social_login
        .iter()
        .flat_map(|social| social.providers.iter())
        .filter(|provider| provider.is_configured())
        .map(|provider| provider.to_schema(&panel, social_logins::redirect_url(&panel, provider)))
        .collect();
    let form = form::<P>(&panel).to_schema();
    inertia::render(
        PageComponent::AuthLogin,
        props! {
            iconNodes => icon_nodes::of(&(&form, &social_providers)),
            form,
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

// Each failure counts against the login's and the address's limits.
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
        (format!("halogen.login:{}|{ip}", login_key(login)), LOGIN_LIMIT),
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

fn form<P: Login>(panel: &AnyPanel<P::User>) -> Form<P::Data> {
    P::form(Form::new().columns(1), LoginFields::new(panel))
}

// Invalid input rather than an error page, so that the login pages keep their forms.
pub(crate) fn throttled<U: PanelUser>(panel: &AnyPanel<U>, field: &str, too_many: &TooManyAttempts) -> laravel::Error {
    let seconds = usize::try_from(too_many.retry_after().as_millis().div_ceil(1000))
        .unwrap_or(usize::MAX)
        .max(1);
    InvalidInput::new()
        .with(field, panel.trans_choice("auth.throttled", seconds))
        .into()
}
