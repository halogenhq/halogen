use laravel::http::middleware::{PreventRequestForgery, TokenMismatch};
use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use crate::http::PanelUser;
use crate::{Admin, Panel, PanelId};

/// Runs `PreventRequestForgery`, and turns its [`TokenMismatch`] for an Inertia visit, such as a
/// save after the session expired, into a redirect back with a toast, so that the page and its form
/// stay rather than giving way to an error page (`LR/docs/inertia.md#expired-pages`). It runs inside
/// Inertia's middleware, which flashes the toast. Any other `403`, such as a policy's denial, goes
/// on as it is. A JSON or Precognition request keeps the framework's `403` with its
/// `X-CSRF-Error: token-mismatch` header, and so does every request of a panel
/// [`without_error_notifications`](Panel::without_error_notifications).
pub(crate) struct PageExpired<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for PageExpired<U, P> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let visit = request.header("x-inertia").is_some() && request.header("precognition").is_none();
        match PreventRequestForgery::new().handle(request, next).await {
            Err(error) if visit && error.is::<TokenMismatch>() => {
                // Halogen's own wording: the panel's wording of a `403` tells of a denial.
                let Some(toast) = self.0.notifications.errors.message(self.0.trans("errors.expired", &[])) else {
                    return Err(error);
                };
                toast.send()?;
                // A 303, so that the browser follows a `PATCH` with a `GET`.
                Ok(Redirect::back().status(303).into_response())
            }
            result => result,
        }
    }
}
