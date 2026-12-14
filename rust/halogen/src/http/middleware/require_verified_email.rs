use laravel::http::{Method, Middleware, Next};
use laravel::prelude::*;

use crate::http::PanelUser;
use crate::http::handlers::verification::SEND_LINK;
use crate::{Admin, Panel, PanelId};

/// Keeps a user who hasn't verified their email address on the panel's prompt, when the panel has
/// [`email_verification`](Panel::email_verification). It runs after [`Authenticate`](super::Authenticate).
///
/// laravel-rust's `RequireVerifiedEmail` would send the user to the application's notice page instead.
/// A `GET` that isn't a prefetch is kept as the page to return to once the address is verified, and a
/// request that expects JSON gets a `403`.
pub(crate) struct RequireVerifiedEmail<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for RequireVerifiedEmail<U, P> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let Some(verification) = self.0.auth.verification else {
            return Ok(next.run(request).await);
        };
        let user = request.user::<U>().await?;
        if user.as_ref().is_none_or(verification.is_verified) {
            // A profile's save that kept the address verified needs no link.
            let session = request.session()?;
            if session.has(SEND_LINK) {
                session.forget(SEND_LINK);
            }
            return Ok(next.run(request).await);
        }
        if request.expects_json() {
            return Err(laravel::abort_with(
                403,
                self.0.trans("auth.email_verification.unverified", &[]),
            ));
        }
        if *request.method() == Method::GET && !request.prefetch() {
            request.session()?.put("url.intended", request.full_url());
        }
        Ok(Redirect::to(self.0.url("/verify-email")).into_response())
    }
}
