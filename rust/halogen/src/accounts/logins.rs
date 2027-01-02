// One login leaves one `LoggedIn`, whichever of the application's panels and pages it came through. The session keeps the
// user whose login a panel told of.

use laravel::auth::{Auth, Authenticatable};
use laravel::http::Request;
use laravel::session::Session;
use serde_json::Value;

use super::{idle, impersonation, marks};
use crate::PanelUser;
use crate::events::{LoggedIn, dispatch_security};
use crate::http::middleware::{is_session_read_only, panel_access};
use crate::panel::AnyPanel;

const TOLD: &str = "halogen.login_told";

// As a login of the panel's own ends.
pub(crate) async fn tell<U: PanelUser>(panel: &AnyPanel<U>, request: &Request, user: &U) -> laravel::Result<()> {
    dispatch(panel, request, serde_json::to_value(user.auth_id())?, false).await
}

// A login that the panel's own pages didn't make, once the panel lets its user in: one on a page of the application's, or
// of a remember cookie, which Laravel's guard logs in as it reads the user, on one request.
pub(crate) async fn tell_elsewhere<U: PanelUser>(
    panel: &AnyPanel<U>,
    request: &Request,
    auth: &Auth<U>,
) -> laravel::Result<()> {
    let remembered = auth.via_remember().await?;
    let is_lost = is_session_read_only(request) || idle::has_ended(request);
    let Some(user) = auth.user().await?.filter(|_| remembered || !is_lost) else {
        return Ok(());
    };
    let session = request.session()?;
    if !remembered && panel.auth.guard.is_none() && !idle::is_held(session, &user)? {
        return Ok(());
    }
    let id = idle::at_the_keyboard(panel, session, &user)?;
    if !remembered && session.get::<Value>(&marks::key::<U>(TOLD)).as_ref() == Some(&id) {
        return Ok(());
    }
    if !panel_access(panel, &user).await?.allowed() || !remembered && awaits_challenge(panel, session, &user).await? {
        return Ok(());
    }
    dispatch(panel, request, id, remembered).await
}

// Of a sign-up, whose own event tells of its login too, and of one who begins to act as another.
pub(crate) fn keep_told<U: Authenticatable>(session: &Session, user: &U) -> laravel::Result<()> {
    session.put(&marks::key::<U>(TOLD), serde_json::to_value(user.auth_id())?);
    Ok(())
}

pub(crate) fn forget<U: Authenticatable>(session: &Session) {
    session.forget(&marks::key::<U>(TOLD));
}

async fn awaits_challenge<U: PanelUser>(panel: &AnyPanel<U>, session: &Session, user: &U) -> laravel::Result<bool> {
    match &panel.auth.multi_factor_authentication {
        Some(mfa) if mfa.is_enabled(user) => Ok(!impersonation::has_passed_challenge(panel, session, user).await?),
        _ => Ok(false),
    }
}

async fn dispatch<U: PanelUser>(
    panel: &AnyPanel<U>,
    request: &Request,
    actor: Value,
    remembered: bool,
) -> laravel::Result<()> {
    request.session()?.put(&marks::key::<U>(TOLD), &actor);
    dispatch_security(LoggedIn {
        panel: panel.path.to_string(),
        actor,
        ip: request.ip().to_string(),
        remembered,
    })
    .await;
    Ok(())
}
