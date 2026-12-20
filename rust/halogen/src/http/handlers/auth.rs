use std::net::{IpAddr, Ipv6Addr};

use laravel::auth::events as laravel_events;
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
use crate::auth::timebox::Timebox;
use crate::auth::{AuthSlugs, Login, LoginFields, confirmation, login_key, multi_factor_authentication, validate};
use crate::events::{Lockout, LoggedIn, LoggedOut, LoginFailed, dispatch_reported, dispatch_security};
use crate::form::{Form, FormSpec};
use crate::http::handlers::{dashboard, multi_factor_challenge, registrations, social_logins};
use crate::http::precognition::Precognition;
use crate::icon_nodes;
use crate::panel::AnyPanel;
use crate::resource::{Write, WriteKind};
use crate::schema::PageComponent;
use crate::{Panel, PanelUser};

const LOGIN_LIMIT: Limit = Limit::per_minute(5);

pub(crate) const TURN_SECONDS: i64 = 10;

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

    pub(crate) async fn lock_out(&self, too_many: &TooManyAttempts) {
        dispatch_security(Lockout {
            panel: self.panel.to_owned(),
            login: self.login.to_owned(),
            ip: self.ip.to_string(),
        })
        .await;
        dispatch_reported(laravel_events::LoginThrottled {
            login: self.login.to_owned(),
            ip: self.ip,
            retry_after: too_many.retry_after(),
        })
        .await;
    }

    pub(crate) async fn fail<U: PanelUser>(&self, user: Option<U>) {
        dispatch_security(LoginFailed {
            panel: self.panel.to_owned(),
            login: self.login.to_owned(),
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
    let write = Write::sent(WriteKind::Form, input, Precognition::current());
    let (data, values) = validate(&form::<P>(&panel), write).await?;
    let credentials = credentials?;
    let login = values.get(login_field).and_then(Value::as_str).unwrap_or_default();

    // One bucket for the login from the network, and one for the network whatever the login, so
    // that a network can't try one password on many accounts. The network's logins take turns
    // through the check, the password and the count, so that several at once can't all pass the
    // check before the first failure counts. A network is an IPv4 address or an IPv6 `/64`, which
    // one host holds whole.
    let ip = network(request.ip());
    let buckets = [
        (format!("halogen.login:{}|{ip}", login_key(login)), LOGIN_LIMIT),
        (format!("halogen.login.ip:{ip}"), panel.auth.login_rate_limit),
    ];
    let attempt = Attempt {
        panel: &panel.path,
        login,
        ip: request.ip(),
    };
    let request = &request;
    let checked = cache::lock(&format!("halogen.login.turn:{ip}"), TURN_SECONDS.seconds())?
        .block(TURN_SECONDS.seconds())
        .get(async || {
            for (key, limit) in &buckets {
                if let Err(too_many) = rate_limit::check(key, *limit).await? {
                    attempt.lock_out(&too_many).await;
                    return Err(throttled(&panel, login_field, &too_many));
                }
            }
            attempt.begin(credentials.remember).await;
            let (refusal, denied) = match P::authenticate(data, request).await {
                Err(refusal) => (refusal, None),
                Ok(()) => match auth.validate(login, &credentials.password).await? {
                    Some(user) if panel.access.rule.check(&user).await?.allowed() => return Ok(Ok(user)),
                    denied => {
                        let refusal = InvalidInput::new().with(login_field, panel.trans("auth.login.failed", &[]));
                        (refusal.into(), denied)
                    }
                },
            };
            for (key, limit) in &buckets {
                rate_limit::hit(key, *limit).await?;
            }
            attempt.fail(denied).await;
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
    confirmation::record_login(request.session()?, &user)?;
    dispatch_security(LoggedIn {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
        ip,
        remembered: false,
    })
    .await;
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

// The rule of the framework's `Request::ip_network`, which laravel-rust 0.4 doesn't have.
fn network(ip: IpAddr) -> String {
    match ip.to_canonical() {
        IpAddr::V4(address) => address.to_string(),
        IpAddr::V6(address) => format!("{}/64", Ipv6Addr::from_bits(address.to_bits() & !u128::from(u64::MAX))),
    }
}

fn form<P: Login>(panel: &AnyPanel<P::User>) -> FormSpec {
    P::form(Form::new().columns(1), LoginFields::new(panel)).into()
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

#[cfg(test)]
mod tests {
    use super::network;

    #[test]
    fn an_ipv6_address_counts_in_its_slash_64_and_an_ipv4_address_alone() {
        for (ip, counted) in [
            ("203.0.113.7", "203.0.113.7"),
            ("2001:db8:1:2:3:4:5:6", "2001:db8:1:2::/64"),
            ("2001:DB8:1:2::1", "2001:db8:1:2::/64"),
            ("2001:db8:1:3::1", "2001:db8:1:3::/64"),
            ("::1", "::/64"),
            ("::ffff:203.0.113.7", "203.0.113.7"),
        ] {
            assert_eq!(network(ip.parse().unwrap()), counted, "{ip}");
        }
    }
}
