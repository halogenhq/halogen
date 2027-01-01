use std::net::IpAddr;

use laravel::auth::events as laravel_events;
use laravel::auth::{Auth, Authenticatable, InvalidCredentials, TwoFactorRequired};
use laravel::hash::Password;
use laravel::http::StatusCode;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit, TooManyAttempts};
use laravel::session::Session;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use crate::PanelId;
use crate::accounts::timebox::Timebox;
use crate::accounts::{
    LOGIN_PATH, Login, PanelLogin, REQUEST_PASSWORD_RESET_PATH, confirmation, idle, login_form, login_key,
    multi_factor_authentication, validate,
};
use crate::cache_lock::locked;
use crate::events::{Lockout, LoggedIn, LoggedOut, LoginFailed, LoginFailure, dispatch_reported, dispatch_security};
use crate::form::FieldAccess;
use crate::http::handlers::{dashboard, multi_factor_challenge, registrations, social_logins};
use crate::http::precognition::Precognition;
use crate::icon_nodes;
use crate::panel::AnyPanel;
use crate::resource::{Write, WriteKind};
use crate::schema::PageComponent;
use crate::{Panel, PanelUser};

const LOGIN_LIMIT: Limit = Limit::per_minute(5);

pub(crate) const TURN_SECONDS: i64 = 10;

pub(crate) fn routes<P: Login, I: PanelId>(route: &mut Router) {
    route.get(LOGIN_PATH, show_login::<P, I>);
    route.post(LOGIN_PATH, login::<P, I>);
}

// Of a panel without a password login.
pub(crate) fn page_routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.get(LOGIN_PATH, show_login::<PanelLogin<U>, I>);
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct Credentials {
    password: Password,
    #[serde(default)]
    remember: bool,
}

pub(crate) async fn show_login<P: Login, I: PanelId>(panel: Inject<Panel<P::User, I>>, session: Session) -> Page {
    let social_providers: Vec<_> = panel
        .auth
        .social_login
        .iter()
        .flat_map(|social| social.providers.iter())
        .filter(|provider| provider.is_configured())
        .map(|provider| provider.to_schema(&panel, social_logins::redirect_url(&panel, provider)))
        .collect();
    let mut access = FieldAccess::default();
    if !panel.auth.remembers(true) {
        access.hide("remember");
    }
    let form = panel
        .auth
        .password_login
        .then(|| login_form::<P>(&panel).to_schema_for(&access));
    let mut props = props! {
        iconNodes => icon_nodes::of(&(&form, &social_providers)),
        requestPasswordResetUrl => panel
            .auth.password_reset
            .map(|_| panel.url(REQUEST_PASSWORD_RESET_PATH)),
        passkeyLoginUrl => passkey_login_url(&panel),
        registrationUrl => panel.auth.registration.map(|_| registrations::url(&panel)),
        socialProviders => social_providers,
    };
    if let Some(form) = form {
        props.insert("form", form);
        props.insert("url", panel.login_url());
    }
    let ended_after = idle::ended_after(&session);
    if let Some(limit) = ended_after {
        props.insert("idleTimeout", limit);
    }
    let has_expired = idle::has_expired(&session);
    if has_expired {
        props.insert("hasExpired", true);
    }
    let page = inertia::render(PageComponent::AuthLogin, props).without_ssr();
    // Each tab keeps a history of its own.
    if has_expired || ended_after.is_some() {
        page.clear_history()
    } else {
        page
    }
}

#[cfg(feature = "passkeys")]
fn passkey_login_url<U: PanelUser>(panel: &AnyPanel<U>) -> Option<String> {
    panel
        .auth
        .passkey_login
        .map(|_| crate::http::handlers::passkey_logins::url(panel))
}

#[cfg(not(feature = "passkeys"))]
fn passkey_login_url<U: PanelUser>(_: &AnyPanel<U>) -> Option<String> {
    None
}

// Laravel's guard dispatches its events for a login of its own, and the panel checks the credentials apart from it.
pub(crate) struct Attempt<'a> {
    pub(crate) panel: &'a str,
    pub(crate) login: &'a str,
    pub(crate) ip: IpAddr,
}

impl Attempt<'_> {
    pub(crate) async fn begin(&self, remember: bool) {
        dispatch_reported(laravel_events::AttemptingLogin {
            login: self.login.to_owned(),
            remember,
        })
        .await;
    }

    async fn record_lockout(&self) {
        dispatch_security(Lockout {
            panel: self.panel.to_owned(),
            login: self.login.to_owned(),
            ip: self.ip.to_string(),
        })
        .await;
    }

    pub(crate) async fn lock_out(&self, too_many: &TooManyAttempts) {
        self.record_lockout().await;
        dispatch_reported(laravel_events::LoginThrottled {
            login: self.login.to_owned(),
            ip: self.ip,
            retry_after: too_many.retry_after(),
        })
        .await;
    }

    pub(crate) async fn fail<U: PanelUser>(&self, user: Option<U>, reason: LoginFailure) {
        dispatch_security(LoginFailed {
            panel: self.panel.to_owned(),
            login: self.login.to_owned(),
            reason,
            ip: self.ip.to_string(),
        })
        .await;
        dispatch_reported(laravel_events::LoginFailed {
            user,
            login: self.login.to_owned(),
        })
        .await;
    }
}

// Each failure counts against the login's and the network's limits.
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
    let write = Write::unversioned(WriteKind::Form, input).asking(Precognition::current());
    let (data, values) = validate(&login_form::<P>(&panel), write).await?;
    let credentials = credentials?;
    let remember = panel.auth.remembers(credentials.remember);
    let login = values.get(login_field).and_then(Value::as_str).unwrap_or_default();

    // One bucket for the login from the network, and one for the network whatever the login, so
    // that a network can't try one password on many accounts. The network's logins take turns
    // through the check, the password and the count, so that several at once can't all pass the
    // check before the first failure counts. A network is an IPv4 address or an IPv6 `/64`, as the
    // framework's own limits count.
    let network = request.ip_network();
    let buckets = [
        (format!("halogen.login:{}|{network}", login_key(login)), LOGIN_LIMIT),
        (format!("halogen.login.ip:{network}"), panel.auth.login_rate_limit),
    ];
    let attempt = Attempt {
        panel: &panel.path,
        login,
        ip: request.ip(),
    };
    let request = &request;
    let checked = locked(&format!("halogen.login.turn:{network}"), TURN_SECONDS, async || {
        for (key, limit) in &buckets {
            if let Err(too_many) = rate_limit::check(key, *limit).await? {
                attempt.lock_out(&too_many).await;
                return Err(throttled(&panel, login_field, &too_many));
            }
        }
        attempt.begin(remember).await;
        let (refusal, denied, reason) = match P::authenticate(data, request).await {
            Err(refusal) => (refusal, None, LoginFailure::LoginPage),
            Ok(()) => {
                let denied = match auth.validate(login, &credentials.password).await {
                    Ok(user) if panel.access.rule.check(&user).await?.allowed() => return Ok(Ok(user)),
                    Ok(user) => Some(user),
                    Err(error) if error.is::<InvalidCredentials>() => None,
                    // Laravel's own limit, which failures on the application's login page count against too. It has
                    // dispatched its event, and its message has the seconds.
                    Err(error) => {
                        let Some(refusal) = error.downcast_ref::<InvalidInput>().cloned() else {
                            return Err(error);
                        };
                        attempt.record_lockout().await;
                        return Err(refusal.into());
                    }
                };
                let message = if denied.is_some() && laravel::config().app.debug {
                    "auth.login.refused"
                } else {
                    "auth.login.failed"
                };
                let refusal = InvalidInput::new().with(login_field, panel.trans(message, &[]));
                let reason = LoginFailure::of(denied.as_ref());
                (refusal.into(), denied, reason)
            }
        };
        for (key, limit) in &buckets {
            rate_limit::hit(key, *limit).await?;
        }
        attempt.fail(denied, reason).await;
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
        multi_factor_authentication::begin(request.session()?, &panel.path, &user, remember)?;
        return Ok(Redirect::to(panel.url(multi_factor_challenge::PATH)));
    }

    log_in::<P::User, I>(&auth, request.session()?, &user, remember).await?;
    dispatch_security(LoggedIn {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
        ip: request.ip().to_string(),
        remembered: false,
    })
    .await;
    Ok(Redirect::intended(dashboard::show::<P::User, I>, ()))
}

// A user of Laravel's own second factor gets `TwoFactorRequired`, which leads to the application's challenge page, and
// that page back to the intended one.
pub(crate) async fn log_in<U: PanelUser, I: PanelId>(
    auth: &Auth<U>,
    session: &Session,
    user: &U,
    remember: bool,
) -> laravel::Result<()> {
    let logged_in = auth.login(user).with_two_factor().remember(remember).await;
    if let Err(error) = &logged_in
        && error.is::<TwoFactorRequired>()
        && !session.has("url.intended")
    {
        session.put("url.intended", laravel::url::route(dashboard::show::<U, I>, ())?);
    }
    logged_in?;
    confirmation::record_login(session, user)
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

// Invalid input rather than an error page, so that the login pages keep their forms.
pub(crate) fn throttled<U: PanelUser>(panel: &AnyPanel<U>, field: &str, too_many: &TooManyAttempts) -> laravel::Error {
    let seconds = usize::try_from(too_many.retry_after().as_millis().div_ceil(1000))
        .unwrap_or(usize::MAX)
        .max(1);
    InvalidInput::new()
        .with(field, panel.trans_choice("auth.throttled", seconds))
        .into()
}
