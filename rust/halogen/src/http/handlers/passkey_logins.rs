use laravel::auth::Auth;
use laravel::cache;
use laravel::http::header;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::rate_limit;
use laravel::session::Session;
use laravel::validation::InvalidInput;

use crate::auth::multi_factor_authentication::{self as mfa, PasskeyManagement};
use crate::auth::timebox::Timebox;
use crate::auth::{AuthSlugs, confirmation};
use crate::events::{Lockout, LoggedIn, LoginFailed, LoginFailure, dispatch_security};
use crate::http::handlers::auth::{TURN_SECONDS, throttled};
use crate::http::handlers::dashboard;
use crate::panel::AnyPanel;
use crate::{Panel, PanelId, PanelUser};

const FIELD: &str = "credential";

// An assertion names its passkey, not a login.
const LOGIN: &str = "passkey";

pub(crate) const ENDPOINTS_PATH: &str = "/.well-known/passkey-endpoints";

// The login page asks for options as it opens, for the login field's autofill, so a network's visitors share one a second.
pub(crate) fn routes<U: PanelUser, I: PanelId>(route: &mut Router, slugs: &AuthSlugs) {
    let path = path(slugs);
    route
        .get(&path, create::<U, I>)
        .middleware(Throttle::per_minute(60).bucket("halogen.passkey-login"));
    route.post(&path, store::<U, I>);
}

pub(crate) fn url<U: PanelUser>(panel: &AnyPanel<U>) -> String {
    panel.root_url(&path(&panel.auth.slugs))
}

fn path(slugs: &AuthSlugs) -> String {
    format!("/{}/passkey", slugs.login)
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct Assertion {
    #[serde(default)]
    credential: String,
    #[serde(default)]
    remember: bool,
}

pub(crate) async fn create<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    session: Session,
) -> laravel::Result<Response> {
    let options = passkeys(&panel)?.start_login(&panel.path, &session.id()).await?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(options)).into_response())
}

// A failure counts against the network's limit of failed logins, under the login's turn, and every answer waits out
// the login's timebox, so that an assertion of an unknown passkey answers after the time of a known one's.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    auth: Auth<U>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    let passkeys = passkeys(&panel)?;
    let timebox = Timebox::start(panel.auth.timebox);
    request.load_input().await?;
    let sent: Assertion = request.parse()?;
    let session_id = request.session()?.id();
    let network = request.ip_network();
    let bucket = format!("halogen.login.ip:{network}");
    let limit = panel.auth.login_rate_limit;
    let checked = cache::lock(&format!("halogen.login.turn:{network}"), TURN_SECONDS.seconds())?
        .block(TURN_SECONDS.seconds())
        .get(async || {
            if let Err(too_many) = rate_limit::check(&bucket, limit).await? {
                dispatch_security(Lockout {
                    panel: panel.path.to_string(),
                    login: LOGIN.to_owned(),
                    ip: request.ip().to_string(),
                })
                .await;
                return Err(throttled(&panel, FIELD, &too_many));
            }
            let reason = match passkeys
                .finish_login(&panel.path, &session_id, &sent.credential)
                .await?
            {
                Some(user) if panel.access.rule.check(&user).await?.allowed() => return Ok(Ok(user)),
                denied => LoginFailure::of(denied.as_ref()),
            };
            rate_limit::hit(&bucket, limit).await?;
            dispatch_security(LoginFailed {
                panel: panel.path.to_string(),
                login: LOGIN.to_owned(),
                reason,
                ip: request.ip().to_string(),
            })
            .await;
            let refusal = InvalidInput::new().with(FIELD, panel.trans("auth.login.passkey.failed", &[]));
            Ok(Err(laravel::Error::from(refusal)))
        })
        .await?;
    timebox.wait().await;
    let user = checked?;

    auth.login(&user).remember(sent.remember).await?;
    let session = request.session()?;
    confirmation::record_login(session, &user)?;
    // The passkey proved the device and its biometric or PIN, which the second factor asks for.
    mfa::pass(session, &user).await?;
    dispatch_security(LoggedIn {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
        ip: request.ip().to_string(),
        remembered: false,
    })
    .await;
    Ok(Redirect::intended(dashboard::show::<U, I>, ()))
}

// Where a password manager sends its user to add a passkey and to manage theirs, as the W3C's passkey endpoints say. A
// tenant's profile is under the tenant, which a request without the user's cookies can't tell, so a panel with tenants
// points at its home, which leads the user to their tenant.
pub(crate) async fn endpoints<U: PanelUser, I: PanelId>(panel: Inject<Panel<U, I>>) -> laravel::Result<Response> {
    let profile = panel
        .auth
        .profile
        .and_then(|profile| panel.pages.iter().find(|page| page.page_type() == profile.page));
    let url = match profile {
        Some(page) if !panel.tenancy.is_enabled() => panel.root_url(&format!("/{}", page.slug())),
        _ => panel.root_url(""),
    };
    let body = serde_json::json!({ "enroll": url, "manage": url });
    Ok(([(header::CACHE_CONTROL, "public, max-age=3600")], Json(body)).into_response())
}

fn passkeys<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<&dyn PasskeyManagement<U>> {
    panel
        .auth
        .multi_factor_authentication
        .as_deref()
        .and_then(|mfa| mfa.passkeys.as_deref())
        .ok_or_else(|| laravel::abort(404))
}
