use laravel::auth::Auth;
use laravel::axum::extract::FromRequestParts;
use laravel::axum::http;
use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use super::{is_held, panel_access};
use crate::events::{LoggedIn, dispatch_security};
use crate::panel::AnyPanel;
use crate::{Admin, Panel, PanelId, PanelUser};

// Laravel's guard logs the user of a remember cookie in as it reads them, on one request. It stands outside Inertia's
// middleware and the CSRF check, which may answer that request themselves.
pub(crate) struct RecordRememberedLogin<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for RecordRememberedLogin<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            if is_held(&request) {
                return Ok(next.run(request).await);
            }
            let (mut parts, body) = request.into_http().into_parts();
            let auth = Auth::<U>::from_request_parts(&mut parts, &()).await?;
            let request = Request::from_http(http::Request::from_parts(parts, body));
            // A user who can't be read fails the request further in, where the panel draws the error.
            if let Ok(Some(user)) = remembered(&self.0, &auth).await {
                dispatch_security(LoggedIn {
                    panel: self.0.path.to_string(),
                    actor: serde_json::to_value(user.auth_id())?,
                    ip: request.ip().to_string(),
                    remembered: true,
                })
                .await;
            }
            Ok(next.run(request).await)
        })
    }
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
