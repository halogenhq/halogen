use laravel::http::middleware::{PreventRequestForgery, TokenMismatch};
use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use crate::macro_support::boxed;
use crate::{Panel, PanelId, PanelUser};

// The CSRF check, after which an expired session's save goes back with a toast, so that its form stays.
pub(super) async fn check_forgery<U: PanelUser, P: PanelId>(
    panel: &Panel<U, P>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let visit = request.header("x-inertia").is_some() && !request.is_attempting_precognition();
    let guard = PreventRequestForgery::new();
    match boxed(|| guard.handle(request, next)).await {
        Err(error) if visit && error.is::<TokenMismatch>() => {
            // Halogen's own wording: the panel's wording of a `403` tells of a denial.
            let Some(toast) = panel.notifications.errors.message(panel.trans("errors.expired", &[])) else {
                return Err(error);
            };
            toast.send()?;
            // A 303, so that the browser follows a `PATCH` with a `GET`.
            Ok(Redirect::back().status(303).into_response())
        }
        result => result,
    }
}
