use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use super::{detour, request_user};
use crate::auth::multi_factor_authentication as mfa;
use crate::http::handlers::multi_factor_challenge::PATH;
use crate::{Admin, Panel, PanelId, PanelUser};

// The panel's login passes the challenge before it logs anyone in, so this catches a session that logged in elsewhere,
// such as the host's login page or a remember cookie.
pub(crate) struct RequireMultiFactorChallenge<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for RequireMultiFactorChallenge<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let Some(multi_factor_authentication) = &self.0.auth.multi_factor_authentication else {
                return Ok(next.run(request).await);
            };
            let Some(user) = request_user::<U>(&request).await? else {
                return Ok(next.run(request).await);
            };
            if !multi_factor_authentication.is_enabled(&user) || mfa::has_passed(request.session()?, &user)? {
                return Ok(next.run(request).await);
            }
            if request.expects_json() {
                return Err(laravel::abort_with(
                    403,
                    self.0.trans("auth.multi_factor.challenge.required", &[]),
                ));
            }
            detour(&request, Redirect::to(self.0.url(PATH)).into_response())
        })
    }
}
