use laravel::http::middleware::PreventRequestForgery;
use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use crate::http::PanelUser;
use crate::schema::Status;
use crate::{Notification, Panel};

/// Runs `PreventRequestForgery`, and turns its `419` for an Inertia visit, such as a save after the
/// session expired, into a redirect back with a toast, so that the page and its form stay rather
/// than giving way to an error page (`LR/docs/inertia.md#expired-pages`). It runs inside Inertia's
/// middleware, which flashes the toast. A JSON or Precognition request keeps its `419`.
pub struct PageExpired<U>(pub Panel<U>);

impl<U: PanelUser> Middleware for PageExpired<U> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let visit = request.header("x-inertia").is_some() && request.header("precognition").is_none();
        match PreventRequestForgery::new().handle(request, next).await {
            Err(error) if visit && error.status().as_u16() == 419 => {
                Notification::new(self.0.trans("errors.expired", &[]))
                    .status(Status::Danger)
                    .send()?;
                // A 303, so that the browser follows a `PATCH` with a `GET`.
                Ok(Redirect::back().status(303).into_response())
            }
            result => result,
        }
    }
}
