use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use super::{detour, is_session_read_only, request_user};
use crate::http::handlers::verification::SEND_LINK;
use crate::{Admin, Panel, PanelId, PanelUser};

// Runs after `Authenticate`. laravel-rust's `RequireVerifiedEmail` would send the user to the application's notice page
// instead.
pub(crate) struct RequireVerifiedEmail<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for RequireVerifiedEmail<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let Some(verification) = self.0.auth.verification else {
                return Ok(next.run(request).await);
            };
            let user = request_user::<U>(&request).await?;
            if user.as_ref().is_none_or(verification.is_verified) {
                // A profile's save that kept the address verified needs no link.
                let session = request.session()?;
                if session.has(SEND_LINK) && !is_session_read_only(&request) {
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
            detour(&request, Redirect::to(self.0.url("/verify-email")).into_response())
        })
    }
}
