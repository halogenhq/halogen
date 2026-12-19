use laravel::http::middleware::{PreventRequestForgery, TokenMismatch};
use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use crate::macro_support::boxed;
use crate::{Admin, Panel, PanelId, PanelUser};

// An expired session's save goes back with a toast, so that its form stays.
pub(crate) struct PageExpired<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for PageExpired<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let visit = request.header("x-inertia").is_some() && !request.is_attempting_precognition();
            let guard = PreventRequestForgery::new();
            match boxed(|| guard.handle(request, next)).await {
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
        })
    }
}
