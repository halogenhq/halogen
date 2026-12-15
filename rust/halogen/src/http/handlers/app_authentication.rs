// The answer alone holds the secret, so that it never enters the page's props or the browser's history.

use laravel::http::header;
use laravel::inertia;
use laravel::prelude::*;
use laravel::session::Session;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::auth::Challenge;
use crate::auth::multi_factor_authentication::{self as mfa, AppManagement};
use crate::http::handlers::multi_factor_challenge::{attempt, multi_factor_authentication};
use crate::panel::AnyPanel;
use crate::schema::props::AppAuthenticationSecret;
use crate::{Notification, Panel, Status};
use crate::{PanelId, PanelUser};

const SECRET: &str = "halogen.multi_factor_authentication.app_secret";

const SECRET_MINUTES: i64 = 10;

#[derive(Serialize, Deserialize)]
struct PendingSecret {
    // Encrypted.
    secret: String,
    expires_at: Timestamp,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct ConfirmSecret {
    #[validate(required)]
    code: String,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Confirmation {
    code: Option<String>,
    recovery_code: Option<String>,
}

// The session keeps it, encrypted, for 10 minutes, until a code confirms it.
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

pub(crate) fn app<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<&dyn AppManagement<U>> {
    multi_factor_authentication(panel)?
        .app
        .as_deref()
        .ok_or_else(|| laravel::abort(404))
}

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

pub(crate) fn invalid<U: PanelUser>(panel: &AnyPanel<U>, field: &str, key: &str) -> laravel::Error {
    InvalidInput::new().with(field, panel.trans(key, &[])).into()
}
