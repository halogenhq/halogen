use laravel::http::{Method, Middleware, Next};
use laravel::prelude::*;

use crate::http::PanelUser;
use crate::{Admin, Panel, PanelId};

/// The set-up page's path under the panel's.
pub(crate) const SET_UP_PATH: &str = "/multi-factor-authentication/set-up";

/// Sends a logged-in user whom the panel's
/// [`required_for`](crate::auth::MultiFactorAuthentication::required_for) covers, and who has no
/// second factor on, to the set-up page, as Filament's middleware of the same name. It runs after
/// [`RequireMultiFactorChallenge`](super::RequireMultiFactorChallenge).
///
/// A `GET` that isn't a prefetch is kept as the page to return to once a factor is on, and a request
/// that expects JSON gets a `403`.
pub(crate) struct EnsureMultiFactorAuthenticationIsEnabled<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for EnsureMultiFactorAuthenticationIsEnabled<U, P> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let Some(multi_factor_authentication) = &self.0.auth.multi_factor_authentication else {
            return Ok(next.run(request).await);
        };
        let Some(user) = request.user::<U>().await? else {
            return Ok(next.run(request).await);
        };
        if multi_factor_authentication.is_enabled(&user) || !multi_factor_authentication.is_required(&user).await? {
            return Ok(next.run(request).await);
        }
        if request.expects_json() {
            return Err(laravel::abort_with(
                403,
                self.0.trans("auth.multi_factor.set_up.required", &[]),
            ));
        }
        if *request.method() == Method::GET && !request.prefetch() {
            request.session()?.put("url.intended", request.full_url());
        }
        Ok(Redirect::to(self.0.url(SET_UP_PATH)).into_response())
    }
}
