use laravel::auth::Auth;
use laravel::prelude::*;

use super::{is_held, panel_access, request_auth};
use crate::events::{LoggedIn, dispatch_security};
use crate::panel::AnyPanel;
use crate::{Panel, PanelId, PanelUser};

// Laravel's guard logs the user of a remember cookie in as it reads them, on one request. It comes before Inertia's
// middleware and the CSRF check, which may answer that request themselves.
pub(super) async fn record_remembered_login<U: PanelUser, P: PanelId>(
    panel: &Panel<U, P>,
    request: Request,
) -> laravel::Result<Request> {
    if is_held(&request) {
        return Ok(request);
    }
    let (request, auth) = request_auth::<U>(request).await?;
    // A user who can't be read fails the request further in, where the panel draws the error.
    if let Ok(Some(user)) = remembered(panel, &auth).await {
        dispatch_security(LoggedIn {
            panel: panel.path.to_string(),
            actor: serde_json::to_value(user.auth_id())?,
            ip: request.ip().to_string(),
            remembered: true,
        })
        .await;
    }
    Ok(request)
}

async fn remembered<U: PanelUser>(panel: &AnyPanel<U>, auth: &Auth<U>) -> laravel::Result<Option<U>> {
    if !auth.via_remember().await? {
        return Ok(None);
    }
    let Some(user) = auth.user().await? else {
        return Ok(None);
    };
    Ok(panel_access(panel, &user).await?.allowed().then_some(user))
}
