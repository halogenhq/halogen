use laravel::auth::Access;
use laravel::axum::extract::FromRequestParts;
use laravel::http::{Method, Middleware, Next, StatusCode};
use laravel::prelude::*;

use super::{detour, is_session_read_only, request_user, unauthenticated};
use crate::accounts::impersonation::impersonator_of;
use crate::events::{ACTOR, AuthorizationDenied, Origin, PANEL, dispatch_security};
use crate::http::memo;
use crate::macro_support::boxed;
use crate::panel::AnyPanel;
use crate::panel_user::enter_user;
use crate::resource::BoxFuture;
use crate::{Admin, Panel, PanelId, PanelUser};

pub(crate) struct Authenticate<U, P: PanelId = Admin>(pub Panel<U, P>);

const DENIED: &str = "halogen.denied";

// For a handler that answers its `403` with something else, so that `Authenticate` still dispatches
// `AuthorizationDenied`.
pub(crate) fn note_denial() {
    laravel::context::add_hidden(DENIED, true);
}

pub(crate) fn panel_access<'a, U: PanelUser>(panel: &'a AnyPanel<U>, user: &'a U) -> BoxFuture<'a, Access> {
    boxed(move || async move {
        let id = (panel.path.to_string(), serde_json::to_string(&user.auth_id())?);
        memo::once(
            id,
            (panel.access.rule.clone(), user.clone()),
            |(access, user)| async move { access.check(&user).await },
        )
        .await
    })
}

impl<U: PanelUser, P: PanelId> Authenticate<U, P> {
    // Lets the user in, then `inner` answers in place of the rest of the stack, which a gate that runs right after
    // takes, so that the two make one middleware.
    pub(crate) async fn admit<F, Fut>(&self, request: Request, next: Next, inner: F) -> laravel::Result<Response>
    where
        F: FnOnce(Request, Next) -> Fut,
        Fut: Future<Output = laravel::Result<Response>>,
    {
        let Some(user) = request_user::<U>(&request).await? else {
            // The application's login page is no Inertia page: an Inertia visit, such as the sign-up's
            // link to the login, loads the page in full, which the application then takes there.
            if self.0.auth.login.is_none() && *request.method() == Method::GET && request.header("x-inertia").is_some()
            {
                return Ok(laravel::inertia::location(request.full_url())?.into_response());
            }
            // Laravel's own middleware asks the session guard, and the host's has answered already.
            if self.0.auth.guard.is_some() {
                return Err(unauthenticated_by_guard::<U>(request).await);
            }
            if self.0.auth.login.is_none() || request.expects_json() {
                return boxed(|| laravel::auth::Authenticate.handle(request, next)).await;
            }
            let login = self.0.redirect_to_own_page(self.0.login_url(), StatusCode::FOUND)?;
            return detour(&request, login);
        };
        if let Ok(session) = request.session()
            && let Some(impersonator) = impersonator_of(&self.0, session, &user)?
        {
            Origin::Impersonation { impersonator }.enter();
        }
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
        enter_user(&user).await;
        laravel::context::add_hidden(PANEL, self.0.path.clone());
        self.0.share_forms(&request).await;
        let response = rendered(inner(request, next).await);
        let denied_otherwise = laravel::context::get_hidden::<bool>(DENIED).unwrap_or_default();
        if response.status() == StatusCode::FORBIDDEN || denied_otherwise {
            dispatch_security(denied(&method, &path)?).await;
        }
        Ok(response)
    }
}

async fn unauthenticated_by_guard<U: PanelUser>(request: Request) -> laravel::Error {
    let (mut parts, _) = request.into_http().into_parts();
    match Authenticated::<U>::from_request_parts(&mut parts, &()).await {
        Err(guest) => guest,
        Ok(_) => laravel::abort(401),
    }
}

impl<U: PanelUser, P: PanelId> Middleware for Authenticate<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            self.admit(
                request,
                next,
                |request, next| async move { Ok(next.run(request).await) },
            )
            .await
        })
    }
}

// An error is the page that the stack draws, as the error of a middleware of its own is.
pub(crate) fn rendered(result: laravel::Result<Response>) -> Response {
    result.unwrap_or_else(|error| Response::from_http(laravel::axum::response::IntoResponse::into_response(error)))
}

pub(crate) struct AllowGuests<U, P: PanelId = Admin>(pub Authenticate<U, P>);

impl<U: PanelUser, P: PanelId> AllowGuests<U, P> {
    // Lets the user in, or a guest through, as `Authenticate::admit` does.
    pub(crate) async fn admit<F, Fut>(&self, request: Request, next: Next, inner: F) -> laravel::Result<Response>
    where
        F: FnOnce(Request, Next) -> Fut,
        Fut: Future<Output = laravel::Result<Response>>,
    {
        if request_user::<U>(&request).await?.is_some() {
            return self.0.admit(request, next, inner).await;
        }
        let panel = &self.0.0;
        laravel::context::add_hidden(PANEL, panel.path.clone());
        panel.share_forms(&request).await;
        Ok(rendered(inner(request, next).await))
    }
}

impl<U: PanelUser, P: PanelId> Middleware for AllowGuests<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            self.admit(
                request,
                next,
                |request, next| async move { Ok(next.run(request).await) },
            )
            .await
        })
    }
}

pub(crate) fn deny_guest<U: PanelUser>(
    panel: &AnyPanel<U>,
    request: &Request,
    denial: laravel::Error,
) -> laravel::Result<Response> {
    let visit = *request.method() == Method::GET && !request.prefetch() && !request.expects_json();
    if panel.auth.login.is_none() || !visit || denial.status() != StatusCode::FORBIDDEN {
        return Err(denial);
    }
    if is_session_read_only(request) {
        return Ok(unauthenticated(request));
    }
    detour(
        request,
        panel.redirect_to_own_page(panel.login_url(), StatusCode::FOUND)?,
    )
}
