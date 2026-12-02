use laravel::http::{Method, Middleware, Next};
use laravel::prelude::*;

use crate::Panel;
use crate::events::{ACTOR, PANEL};
use crate::http::PanelUser;

/// Lets in only logged-in users that the panel's access rule allows. Guests go to the panel's
/// login page, or to the application's when the panel has none.
///
/// The request's context then holds the user's key and the panel's path as the hidden values
/// [`ACTOR`] and [`PANEL`], which the jobs and workflows that the request starts inherit.
pub struct Authenticate<U>(pub Panel<U>);

impl<U: PanelUser> Middleware for Authenticate<U> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let Some(user) = request.user::<U>().await? else {
            if !self.0.login || request.expects_json() {
                return laravel::auth::Authenticate.handle(request, next).await;
            }
            // A prefetch, such as of a hovered row, isn't a page the guest asked to return to.
            if *request.method() == Method::GET && !request.prefetch() {
                request.session()?.put("url.intended", request.full_url());
            }
            return Ok(Redirect::to(self.0.url("/login")).into_response());
        };
        self.0.access.check(&user).await?.authorize()?;
        laravel::context::add_hidden(ACTOR, user.auth_id());
        laravel::context::add_hidden(PANEL, self.0.path);
        Ok(next.run(request).await)
    }
}
