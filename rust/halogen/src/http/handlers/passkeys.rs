use laravel::http::header;
use laravel::prelude::*;
use laravel::session::Session;

use crate::auth::Challenge;
use crate::auth::multi_factor_authentication::{self as mfa, PasskeyManagement};
use crate::http::handlers::app_authentication::invalid;
use crate::http::handlers::multi_factor_challenge::{attempt, multi_factor_authentication};
use crate::panel::AnyPanel;
use crate::tenancy::Segments;
use crate::{Notification, Panel, Status};
use crate::{PanelId, PanelUser};

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct NewPasskey {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required)]
    credential: String,
}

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

fn passkeys<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<&dyn PasskeyManagement<U>> {
    multi_factor_authentication(panel)?
        .passkeys
        .as_deref()
        .ok_or_else(|| laravel::abort(404))
}
