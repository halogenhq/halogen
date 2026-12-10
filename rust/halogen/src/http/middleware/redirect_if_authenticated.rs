use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use crate::http::PanelUser;
use crate::{Admin, Panel, PanelId};

/// Sends logged-in users from the panel's guest pages to the panel's dashboard.
pub(crate) struct RedirectIfAuthenticated<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for RedirectIfAuthenticated<U, P> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if request.authenticated().await? {
            return Ok(Redirect::to(self.0.url("")).into_response());
        }
        Ok(next.run(request).await)
    }
}
