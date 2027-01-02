// The answer alone holds the secret, so that it never enters the page's props or the browser's history.

use laravel::http::header;
use laravel::inertia;
use laravel::prelude::*;
use laravel::session::Session;
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, Rule, Rules};
use serde::{Deserialize, Serialize};

use crate::accounts::multi_factor_authentication::{self as mfa, AppManagement};
use crate::form::Wording;
use crate::http::handlers::multi_factor_challenge::{attempt, factor_changed, multi_factor_authentication};
use crate::panel::AnyPanel;
use crate::schema::props::AppAuthenticationSecret;
use crate::{Notification, Panel, Status};
use crate::{PanelId, PanelUser};

pub(crate) const SECRET: &str = "halogen.multi_factor_authentication.app_secret";

const SECRET_MINUTES: i64 = 10;

#[derive(Serialize, Deserialize)]
struct PendingSecret {
    // Encrypted.
    secret: String,
    expires_at: Timestamp,
}

#[laravel::input]
#[validate(authenticated, rules = Self::rules)]
pub(crate) struct ConfirmSecret {
    code: String,
}

impl ConfirmSecret {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        Ok(rules.field("code", [words.rule("validation.required", Rule::required())]))
    }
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
    factor_changed(&panel, &user, &request, "app", true).await?;
    // The code proved the factor, so the session doesn't meet the challenge for it.
    mfa::pass(session, &user).await?;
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
    request: Request,
) -> laravel::Result<Redirect> {
    let app = app(&panel)?;
    if !app.is_enabled(&user) {
        return Ok(Redirect::back());
    }
    app.disable(&mut user).await?;
    factor_changed(&panel, &user, &request, "app", false).await?;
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

pub(crate) fn invalid<U: PanelUser>(panel: &AnyPanel<U>, field: &str, key: &str) -> laravel::Error {
    InvalidInput::new().with(field, panel.trans(key, &[])).into()
}
