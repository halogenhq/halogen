//! The user's app authentication, which the profile's multi-factor section and the set-up page turn
//! on and off at `{panel}/multi-factor-authentication/app`.
//!
//! Turning it on takes two requests: the first makes a secret, which the session keeps encrypted for
//! 10 minutes and which the answer alone holds, so that it never enters the page's props or the
//! browser's history, and the second confirms it with a code from the app. Turning it off needs a
//! current code or a recovery code, as Filament's actions do. Each code counts against the
//! challenge's 5 attempts a minute.

use laravel::http::header;
use laravel::inertia;
use laravel::prelude::*;
use laravel::session::Session;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::PanelId;
use crate::auth::Challenge;
use crate::auth::multi_factor_authentication::{self as mfa, AppManagement};
use crate::http::PanelUser;
use crate::http::handlers::multi_factor_challenge::{attempt, multi_factor_authentication};
use crate::panel::AnyPanel;
use crate::schema::props::AppAuthenticationSecret;
use crate::{Notification, Panel, Status};

/// The session key of the secret that waits for its code.
const SECRET: &str = "halogen.multi_factor_authentication.app_secret";

/// The minutes that a new secret waits for its code.
const SECRET_MINUTES: i64 = 10;

/// A new secret as the session keeps it.
#[derive(Serialize, Deserialize)]
struct PendingSecret {
    /// The secret, encrypted.
    secret: String,
    expires_at: Timestamp,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct ConfirmSecret {
    #[validate(required)]
    code: String,
}

/// A current code from the app, or one of the user's recovery codes, which confirms a change.
#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Confirmation {
    code: Option<String>,
    recovery_code: Option<String>,
}

/// A new secret, `GET {panel}/multi-factor-authentication/app/create`, as JSON `{ secret, url }` that
/// no cache keeps: the session keeps it, encrypted, for 10 minutes, until a code confirms it.
pub(crate) async fn create<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
) -> laravel::Result<Response> {
    let app = app(&panel)?;
    if app.is_enabled(&user) {
        return Err(laravel::abort(409));
    }
    let secret = app.generate_secret();
    session.put(
        SECRET,
        PendingSecret {
            secret: laravel::crypt::encrypt_string(&secret)?,
            expires_at: (laravel::now() + SECRET_MINUTES.minutes()).timestamp(),
        },
    );
    let url = app.url(&user, &secret, panel.brand())?;
    Ok((
        [(header::CACHE_CONTROL, "no-store")],
        Json(AppAuthenticationSecret { secret, url }),
    )
        .into_response())
}

/// Turns app authentication on, `POST {panel}/multi-factor-authentication/app`, with a code of the
/// secret that [`create`] made. With recovery codes, it flashes them once as `recoveryCodes`, which
/// no page shows again.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(mut user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    let app = app(&panel)?;
    if app.is_enabled(&user) {
        return Err(laravel::abort(409));
    }
    request.load_input().await?;
    let form: ConfirmSecret = request.validate().await?;
    attempt(&panel, &user).await?;
    let session = request.session()?;
    let secret = session
        .get::<PendingSecret>(SECRET)
        .filter(|pending| pending.expires_at >= laravel::now().timestamp())
        .map(|pending| laravel::crypt::decrypt_string(&pending.secret))
        .transpose()?;
    let Some(secret) = secret else {
        return Err(invalid(&panel, "code", "auth.multi_factor.app.expired"));
    };
    let Some(codes) = app.enable(&mut user, secret, &form.code).await? else {
        return Err(invalid(&panel, "code", "auth.multi_factor.challenge.invalid"));
    };
    session.forget(SECRET);
    // The code proved the factor, so the session doesn't meet the challenge for it.
    mfa::pass(session, &user)?;
    if !codes.is_empty() {
        inertia::flash("recoveryCodes", codes)?;
    }
    Notification::new(panel.trans("auth.multi_factor.app.enabled", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}

/// Turns app authentication off, `DELETE {panel}/multi-factor-authentication/app`, with its recovery
/// codes, once a current code or a recovery code confirms it.
pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(mut user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    let app = app(&panel)?;
    if !app.is_enabled(&user) {
        return Ok(Redirect::back());
    }
    request.load_input().await?;
    let confirmation: Confirmation = request.validate().await?;
    confirm(&panel, app, &user, request.session()?, &confirmation).await?;
    app.disable(&mut user).await?;
    Notification::new(panel.trans("auth.multi_factor.app.disabled", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}

/// The panel's app authentication, without which its routes answer `404`.
pub(crate) fn app<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<&dyn AppManagement<U>> {
    multi_factor_authentication(panel)?
        .app
        .as_deref()
        .ok_or_else(|| laravel::abort(404))
}

/// Checks the confirmation of a change to the user's app authentication, after counting it against
/// the challenge's attempts: a current code, which it spends, or else a recovery code, which it
/// spends too. A wrong one is invalid input on its field.
pub(crate) async fn confirm<U: PanelUser>(
    panel: &AnyPanel<U>,
    app: &dyn AppManagement<U>,
    user: &U,
    session: &Session,
    confirmation: &Confirmation,
) -> laravel::Result<()> {
    attempt(panel, user).await?;
    let code = confirmation
        .code
        .as_deref()
        .map(str::trim)
        .filter(|code| !code.is_empty());
    let recovery_code = confirmation
        .recovery_code
        .as_deref()
        .map(str::trim)
        .filter(|code| !code.is_empty());
    let session_id = session.id();
    let (passed, field) = match (code, recovery_code) {
        (Some(code), _) => (
            app.verify(Challenge::new(user, &panel.path, &session_id), code).await?,
            "code",
        ),
        (None, Some(code)) => (app.verify_recovery_code(user, code).await?, "recovery_code"),
        (None, None) => (false, "code"),
    };
    if passed {
        return Ok(());
    }
    let key = match field {
        "recovery_code" => "auth.multi_factor.challenge.invalid_recovery_code",
        _ => "auth.multi_factor.challenge.invalid",
    };
    Err(invalid(panel, field, key))
}

/// The message `key` as invalid input on `field`.
pub(crate) fn invalid<U: PanelUser>(panel: &AnyPanel<U>, field: &str, key: &str) -> laravel::Error {
    InvalidInput::new().with(field, panel.trans(key, &[])).into()
}
