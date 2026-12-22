use laravel::http::{Middleware, Next, StatusCode};
use laravel::prelude::*;

use super::{AllowGuests, Authenticate, detour, is_session_read_only, request_user, whole_page};
use crate::accounts::{confirmation, impersonation};
use crate::http::handlers::multi_factor_challenge::PATH as CHALLENGE_PATH;
use crate::http::handlers::verification::SEND_LINK;
use crate::{Admin, Panel, PanelId, PanelUser};

pub(crate) const SET_UP_PATH: &str = "/multi-factor-authentication/set-up";

// After `Authenticate` and the panel's `auth_middleware`, in this order: a verified email address, the second factor's
// challenge, the second factor that the panel requires, and a recent password confirmation for what asks for one. One
// middleware, since each of a debug build's middlewares takes 30 KiB or more of the request's stack, which also lets
// the user in first where the panel adds no `auth_middleware` between the two. The challenge's own set-up pages leave
// the required set-up out. laravel-rust's `RequireVerifiedEmail` would send the user to the application's notice page
// instead.
pub(crate) struct AccountGates<U, P: PanelId = Admin> {
    panel: Panel<U, P>,
    requires_set_up: bool,
    admits: Option<Admits<U, P>>,
}

enum Admits<U, P: PanelId> {
    Members(Authenticate<U, P>),
    Guests(AllowGuests<U, P>),
}

impl<U, P: PanelId> AccountGates<U, P> {
    pub(crate) const fn new(panel: Panel<U, P>) -> Self {
        Self {
            panel,
            requires_set_up: true,
            admits: None,
        }
    }

    pub(crate) const fn without_set_up(panel: Panel<U, P>) -> Self {
        Self {
            panel,
            requires_set_up: false,
            admits: None,
        }
    }

    pub(crate) fn admitting_members(mut self) -> Self {
        self.admits = Some(Admits::Members(Authenticate(self.panel.clone())));
        self
    }

    pub(crate) fn admitting_guests(mut self) -> Self {
        self.admits = Some(Admits::Guests(AllowGuests(Authenticate(self.panel.clone()))));
        self
    }
}

impl<U: PanelUser, P: PanelId> Middleware for AccountGates<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            match &self.admits {
                None => self.gate(request, next).await,
                Some(Admits::Members(authenticate)) => {
                    authenticate
                        .admit(request, next, |request, next| self.gate(request, next))
                        .await
                }
                Some(Admits::Guests(guests)) => {
                    guests
                        .admit(request, next, |request, next| self.gate(request, next))
                        .await
                }
            }
        })
    }
}

impl<U: PanelUser, P: PanelId> AccountGates<U, P> {
    async fn gate(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let panel = &self.panel;
        let user = request_user::<U>(&request).await?;
        if let Some(verification) = panel.auth.verification {
            if !user.as_ref().is_none_or(verification.is_verified) {
                return refuse(panel, &request, "auth.email_verification.unverified", "/verify-email");
            }
            // A profile's save that kept the address verified needs no link.
            let session = request.session()?;
            if session.has(SEND_LINK) && !is_session_read_only(&request) {
                session.forget(SEND_LINK);
            }
        }
        // The panel's login passes the challenge before it logs anyone in, so this catches a session that logged in
        // elsewhere, such as the host's login page or a remember cookie.
        if let (Some(multi_factor_authentication), Some(user)) = (&panel.auth.multi_factor_authentication, &user) {
            let is_enabled = multi_factor_authentication.is_enabled(user);
            if is_enabled && !impersonation::has_passed_challenge(panel, request.session()?, user).await? {
                return refuse(panel, &request, "auth.multi_factor.challenge.required", CHALLENGE_PATH);
            }
            if self.requires_set_up && !is_enabled && multi_factor_authentication.is_required(user).await? {
                return refuse(panel, &request, "auth.multi_factor.set_up.required", SET_UP_PATH);
            }
        }
        let Some(user) = user else {
            return Ok(next.run(request).await);
        };
        confirm(panel, &user, request, next).await
    }
}

fn refuse<U: PanelUser, P: PanelId>(
    panel: &Panel<U, P>,
    request: &Request,
    key: &str,
    path: &str,
) -> laravel::Result<Response> {
    if request.expects_json() {
        return Err(laravel::abort_with(403, panel.trans(key, &[])));
    }
    detour(request, Redirect::to(panel.url(path)).into_response())
}

// A page or an action that answers `423` for a confirmation sends a visit to the confirm page, which returns to it.
async fn confirm<U: PanelUser, P: PanelId>(
    panel: &Panel<U, P>,
    user: &U,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let session = request.session()?.clone();
    let recent = confirmation::is_recent(panel, &session, user).await?;
    confirmation::note_recent(recent);
    let visit = request.header("x-inertia").is_some() || !request.expects_json();
    let referer = request.header("referer").map(str::to_owned);
    let (reads, page) = (is_session_read_only(&request), whole_page(&request));
    let response = next.run(request).await;
    if response.status() != StatusCode::LOCKED || !confirmation::is_required() {
        return Ok(response);
    }
    if let Some(page) = page {
        return Ok(laravel::inertia::location(page)?.into_response());
    }
    if reads {
        return Ok(response);
    }
    session.put(confirmation::RETURN, confirmation::return_to(panel, referer.as_deref()));
    // A script reads the refusal and visits the confirm page itself.
    if !visit {
        return Ok(response);
    }
    // A 303, so that the browser follows the run's `POST` with a `GET`, to the confirm page under the panel's own
    // path, outside any tenant.
    panel.redirect_to_own_page(panel.root_url(confirmation::PATH), StatusCode::SEE_OTHER)
}

// Inside `AccountGates`, on every route that changes the user's second factors.
pub(crate) struct AllowRequiredSetUp<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for AllowRequiredSetUp<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            if !confirmation::is_noted_recent()
                && let Some(user) = request_user::<U>(&request).await?
                && confirmation::can_set_up_required_factor(&self.0, request.session()?, &user).await?
            {
                confirmation::note_recent(true);
            }
            Ok(next.run(request).await)
        })
    }
}

// Laravel's `password.confirm`.
pub(crate) struct RequireRecentConfirmation<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for RequireRecentConfirmation<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            if !confirmation::is_noted_recent() {
                return Err(confirmation::refuse(&self.0));
            }
            Ok(next.run(request).await)
        })
    }
}
