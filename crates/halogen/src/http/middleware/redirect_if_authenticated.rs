use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use crate::Panel;
use crate::http::PanelUser;

/// Sends logged-in users from the panel's guest pages to the panel's dashboard.
pub struct RedirectIfAuthenticated<U>(pub Panel<U>);

impl<U: PanelUser> Middleware for RedirectIfAuthenticated<U> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if request.authenticated().await? {
            return Ok(Redirect::to(self.0.url("")).into_response());
        }
        Ok(next.run(request).await)
    }
}
