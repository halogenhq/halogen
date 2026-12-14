use laravel::auth::Access;
use laravel::http::{Method, Middleware, Next, StatusCode};
use laravel::prelude::*;

use crate::events::{ACTOR, AuthorizationDenied, Origin, PANEL, dispatch_security};
use crate::http::{PanelUser, memo};
use crate::panel::AnyPanel;
use crate::{Admin, Panel, PanelId};

/// Lets in only logged-in users that the panel's access rule allows. Guests go to the panel's
/// login page, or to the application's when the panel has none.
///
/// The request's context then holds the user's key and the panel's path as the hidden values
/// [`ACTOR`] and [`PANEL`], which the jobs and workflows that the request starts inherit. A `403` to
/// the user, from the access rule or from the route, dispatches [`AuthorizationDenied`], as does a
/// denied write that goes back to its form with the denial as a toast.
pub(crate) struct Authenticate<U, P: PanelId = Admin>(pub Panel<U, P>);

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
pub(crate) async fn panel_access<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<Access> {
    let id = (panel.path.to_string(), serde_json::to_string(&user.auth_id())?);
    memo::once(
        id,
        (panel.access.rule.clone(), user.clone()),
        |(access, user)| async move { access.check(&user).await },
    )
    .await
}

impl<U: PanelUser, P: PanelId> Middleware for Authenticate<U, P> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let Some(user) = request.user::<U>().await? else {
            // The application's login page is no Inertia page: an Inertia visit, such as the sign-up's
            // link to the login, loads the page in full, which the application then takes there.
            if self.0.auth.login.is_none() && *request.method() == Method::GET && request.header("x-inertia").is_some()
            {
                return Ok(laravel::inertia::location(request.full_url())?.into_response());
            }
            if self.0.auth.login.is_none() || request.expects_json() {
                return laravel::auth::Authenticate.handle(request, next).await;
            }
            // A prefetch, such as of a hovered row, isn't a page the guest asked to return to.
            if *request.method() == Method::GET && !request.prefetch() {
                request.session()?.put("url.intended", request.full_url());
            }
            return self.0.redirect_to_own_page(self.0.login_url(), StatusCode::FOUND);
        };
        let denied = |method: &Method, path: &str| -> laravel::Result<AuthorizationDenied> {
            Ok(AuthorizationDenied {
                panel: self.0.path.to_string(),
                actor: serde_json::to_value(user.auth_id())?,
                origin: Origin::current(),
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
        self.0.layout.form_defaults.share();
        let response = next.run(request).await;
        let denied_otherwise = laravel::context::get_hidden::<bool>(DENIED).unwrap_or_default();
        if response.status() == StatusCode::FORBIDDEN || denied_otherwise {
            dispatch_security(denied(&method, &path)?).await;
        }
        Ok(response)
    }
}

/// Lets in guests besides the users that [`Authenticate`] lets in, on the routes that a panel with
/// [`guest_access`](Panel::guest_access) opens to guests: the resources' lists and View pages, whose
/// handlers authorize a guest under the resource's policy. A logged-in user goes through
/// [`Authenticate`], the panel's access rule included.
pub(crate) struct AllowGuests<U, P: PanelId = Admin>(pub Authenticate<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for AllowGuests<U, P> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if request.user::<U>().await?.is_some() {
            return self.0.handle(request, next).await;
        }
        let panel = &self.0.0;
        laravel::context::add_hidden(PANEL, panel.path.clone());
        panel.layout.form_defaults.share();
        Ok(next.run(request).await)
    }
}

/// What a guest whom a resource's policy denies receives: on a visit to a page, the panel's login
/// page, which returns them to the page once they log in, or else `denial`, the policy's answer.
pub(crate) fn deny_guest<U: PanelUser>(
    panel: &AnyPanel<U>,
    request: &Request,
    denial: laravel::Error,
) -> laravel::Result<Response> {
    let visit = *request.method() == Method::GET && !request.prefetch() && !request.expects_json();
    if panel.auth.login.is_none() || !visit || denial.status() != StatusCode::FORBIDDEN {
        return Err(denial);
    }
    request.session()?.put("url.intended", request.full_url());
    panel.redirect_to_own_page(panel.login_url(), StatusCode::FOUND)
}
