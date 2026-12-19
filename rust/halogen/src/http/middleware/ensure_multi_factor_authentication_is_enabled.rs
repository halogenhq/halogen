use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use super::{detour, request_user};
use crate::{Admin, Panel, PanelId, PanelUser};

pub(crate) const SET_UP_PATH: &str = "/multi-factor-authentication/set-up";

// Runs after `RequireMultiFactorChallenge`.
pub(crate) struct EnsureMultiFactorAuthenticationIsEnabled<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for EnsureMultiFactorAuthenticationIsEnabled<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let Some(multi_factor_authentication) = &self.0.auth.multi_factor_authentication else {
                return Ok(next.run(request).await);
            };
            let Some(user) = request_user::<U>(&request).await? else {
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
            detour(&request, Redirect::to(self.0.url(SET_UP_PATH)).into_response())
        })
    }
}
