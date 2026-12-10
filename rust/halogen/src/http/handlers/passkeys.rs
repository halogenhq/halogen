//! The user's passkeys, which the profile's multi-factor section and the set-up page register and
//! remove at `{panel}/multi-factor-authentication/passkeys`.
//!
//! Registering takes two requests, as WebAuthn's ceremony does: the first answers the options that
//! the browser passes to `navigator.credentials.create`, and the second sends the credential that it
//! made, which passes only in the session that started the ceremony, within five minutes.

use laravel::http::header;
use laravel::prelude::*;
use laravel::session::Session;

use crate::PanelId;
use crate::auth::Challenge;
use crate::auth::multi_factor_authentication::{self as mfa, PasskeyManagement};
use crate::http::PanelUser;
use crate::http::handlers::app_authentication::invalid;
use crate::http::handlers::multi_factor_challenge::{attempt, multi_factor_authentication};
use crate::panel::AnyPanel;
use crate::tenancy::Segments;
use crate::{Notification, Panel, Status};

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct NewPasskey {
    #[validate(required, max_length(255))]
    name: String,
    /// The JSON of the browser's `PublicKeyCredential`.
    #[validate(required)]
    credential: String,
}

/// The options of a new passkey's ceremony, `GET {panel}/multi-factor-authentication/passkeys/create`,
/// as JSON that no cache keeps, with the user's passkeys excluded.
pub(crate) async fn create<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
) -> laravel::Result<Response> {
    let passkeys = passkeys(&panel)?;
    let session_id = session.id();
    let options = passkeys
        .start_registration(Challenge::new(&user, &panel.path, &session_id))
        .await?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(options)).into_response())
}

/// Registers the passkey that the browser made, `POST {panel}/multi-factor-authentication/passkeys`,
/// under the name that the user gave it. A credential that doesn't finish the session's ceremony is
/// invalid input on `credential`.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    let passkeys = passkeys(&panel)?;
    request.load_input().await?;
    let form: NewPasskey = request.validate().await?;
    attempt(&panel, &user).await?;
    let session = request.session()?;
    let session_id = session.id();
    let registered = passkeys
        .finish_registration(
            Challenge::new(&user, &panel.path, &session_id),
            &form.name,
            &form.credential,
        )
        .await?;
    if !registered {
        return Err(invalid(&panel, "credential", "auth.multi_factor.passkey.invalid"));
    }
    // The ceremony proved the factor, so the session doesn't meet the challenge for it.
    mfa::pass(session, &user)?;
    Notification::new(panel.trans("auth.multi_factor.passkey.registered", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}

/// Removes the user's passkey `id`, `DELETE {panel}/multi-factor-authentication/passkeys/{id}`.
pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<Redirect> {
    let passkeys = passkeys(&panel)?;
    attempt(&panel, &user).await?;
    if !passkeys.remove(&user, &id).await? {
        return Err(laravel::abort(404));
    }
    Notification::new(panel.trans("auth.multi_factor.passkey.removed", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}

/// The panel's passkeys, without which their routes answer `404`.
fn passkeys<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<&dyn PasskeyManagement<U>> {
    multi_factor_authentication(panel)?
        .passkeys
        .as_deref()
        .ok_or_else(|| laravel::abort(404))
}
