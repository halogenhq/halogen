use laravel::http::middleware::PreventRequestForgery;
use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use crate::http::PanelUser;
use crate::{Admin, Panel, PanelId};

/// Runs `PreventRequestForgery`, and turns its `419` for an Inertia visit, such as a save after the
/// session expired, into a redirect back with a toast, so that the page and its form stay rather
/// than giving way to an error page (`LR/docs/inertia.md#expired-pages`). It runs inside Inertia's
/// middleware, which flashes the toast. A JSON or Precognition request keeps its `419`, and so does
/// every request of a panel [`without_error_notifications`](Panel::without_error_notifications).
pub struct PageExpired<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for PageExpired<U, P> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let visit = request.header("x-inertia").is_some() && request.header("precognition").is_none();
        match PreventRequestForgery::new().handle(request, next).await {
            Err(error) if visit && error.status().as_u16() == 419 => {
                let Some(toast) = self
                    .0
                    .error_notifications
                    .toast(error.status(), || self.0.trans("errors.expired", &[]))
                else {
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
