use laravel::http::{Method, Middleware, Next};
use laravel::prelude::*;

use crate::auth::multi_factor_authentication as mfa;
use crate::http::PanelUser;
use crate::http::handlers::multi_factor_challenge::PATH;
use crate::{Admin, Panel, PanelId};

/// Sends a logged-in user who has a second factor on, and whose session hasn't passed their
/// challenge, to the challenge, when the panel has
/// [`multi_factor_authentication`](Panel::multi_factor_authentication). It runs after
/// [`Authenticate`](super::Authenticate) and [`RequireVerifiedEmail`](super::RequireVerifiedEmail).
///
/// The panel's login passes the challenge before it logs anyone in, so this catches a session that
/// logged in elsewhere in the application, such as through the host's own login page or a remember
/// cookie. A `GET` that isn't a prefetch is kept as the page to return to, and a request that expects
/// JSON gets a `403`.
pub(crate) struct RequireMultiFactorChallenge<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for RequireMultiFactorChallenge<U, P> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let Some(multi_factor_authentication) = &self.0.auth.multi_factor_authentication else {
            return Ok(next.run(request).await);
        };
        let Some(user) = request.user::<U>().await? else {
            return Ok(next.run(request).await);
        };
        let session = request.session()?;
        if !multi_factor_authentication.is_enabled(&user) || mfa::has_passed(session, &user)? {
            return Ok(next.run(request).await);
        }
        if request.expects_json() {
            return Err(laravel::abort_with(
                403,
                self.0.trans("auth.multi_factor.challenge.required", &[]),
            ));
        }
        if *request.method() == Method::GET && !request.prefetch() {
            session.put("url.intended", request.full_url());
        }
        Ok(Redirect::to(self.0.url(PATH)).into_response())
    }
}
