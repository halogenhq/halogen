use laravel::auth::Access;
use laravel::http::{Method, Middleware, Next, StatusCode};
use laravel::prelude::*;

use crate::Panel;
use crate::events::{ACTOR, AuthorizationDenied, PANEL, dispatch_security};
use crate::http::{PanelUser, memo};

/// Lets in only logged-in users that the panel's access rule allows. Guests go to the panel's
/// login page, or to the application's when the panel has none.
///
/// The request's context then holds the user's key and the panel's path as the hidden values
/// [`ACTOR`] and [`PANEL`], which the jobs and workflows that the request starts inherit. A `403` to
/// the user, from the access rule or from the route, dispatches [`AuthorizationDenied`], as does a
/// denied write that goes back to its form with the denial as a toast.
pub struct Authenticate<U>(pub Panel<U>);

/// The hidden context value that marks a request whose `403` a handler answered otherwise, such as a
/// denied write that goes back to its page with a toast.
const DENIED: &str = "halogen.denied";

/// Marks the request as denied, for a handler that answers its `403` with something else, so that
/// [`Authenticate`] still dispatches [`AuthorizationDenied`].
pub(crate) fn note_denial() {
    laravel::context::add_hidden(DENIED, true);
}

/// What the panel's access rule says of `user`, which a request decides once: the props that
/// [`HandleInertiaRequests`](super::HandleInertiaRequests) shares ask first, and [`Authenticate`]
/// reuses the answer.
pub(crate) async fn panel_access<U: PanelUser>(panel: &Panel<U>, user: &U) -> laravel::Result<Access> {
    let id = (panel.path.to_string(), serde_json::to_string(&user.auth_id())?);
    memo::once(id, (panel.access.clone(), user.clone()), |(access, user)| async move {
        access.check(&user).await
    })
    .await
}

impl<U: PanelUser> Middleware for Authenticate<U> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let Some(user) = request.user::<U>().await? else {
            if self.0.login.is_none() || request.expects_json() {
                return laravel::auth::Authenticate.handle(request, next).await;
            }
            // A prefetch, such as of a hovered row, isn't a page the guest asked to return to.
            if *request.method() == Method::GET && !request.prefetch() {
                request.session()?.put("url.intended", request.full_url());
            }
            return Ok(Redirect::to(self.0.login_url()).into_response());
        };
        let denied = |method: &Method, path: &str| -> laravel::Result<AuthorizationDenied> {
            Ok(AuthorizationDenied {
                panel: self.0.path.to_string(),
                actor: serde_json::to_value(user.auth_id())?,
                method: method.to_string(),
                path: path.to_owned(),
            })
        };
        let (method, path) = (request.method().clone(), request.uri().path().to_owned());
        if let Err(error) = panel_access(&self.0, &user).await?.authorize() {
            dispatch_security(denied(&method, &path)?).await;
            return Err(error);
        }
        laravel::context::add_hidden(ACTOR, user.auth_id());
        laravel::context::add_hidden(PANEL, self.0.path.clone());
        self.0.form_defaults.share();
        let response = next.run(request).await;
        let denied_otherwise = laravel::context::get_hidden::<bool>(DENIED).unwrap_or_default();
        if response.status() == StatusCode::FORBIDDEN || denied_otherwise {
            dispatch_security(denied(&method, &path)?).await;
        }
        Ok(response)
    }
}
