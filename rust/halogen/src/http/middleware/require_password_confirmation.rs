use laravel::http::{Middleware, Next, StatusCode};
use laravel::prelude::*;

use super::{is_session_read_only, request_user, whole_page};
use crate::auth::confirmation;
use crate::{Admin, Panel, PanelId, PanelUser};

pub(crate) struct RequirePasswordConfirmation<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for RequirePasswordConfirmation<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let Some(user) = request_user::<U>(&request).await? else {
                return Ok(next.run(request).await);
            };
            let session = request.session()?.clone();
            let recent = confirmation::is_recent(&self.0, &session, &user)?;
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
            session.put(
                confirmation::RETURN,
                confirmation::return_to(&self.0, referer.as_deref()),
            );
            // A script reads the refusal and visits the confirm page itself.
            if !visit {
                return Ok(response);
            }
            // A 303, so that the browser follows the run's `POST` with a `GET`, to the confirm page under the panel's own
            // path, outside any tenant.
            self.0
                .redirect_to_own_page(self.0.root_url(confirmation::PATH), StatusCode::SEE_OTHER)
        })
    }
}

// Inside `RequirePasswordConfirmation`, on every route that changes the user's second factors.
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
