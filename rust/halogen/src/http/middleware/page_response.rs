use laravel::auth::TwoFactorRequired;
use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use super::authenticate::rendered;
use super::maintenance::maintenance_page;
use super::page_expired::check_forgery;
use super::share_navigation::{Viewer, takes_navigation};
use super::version_missing::{misses_version, refused};
use crate::accounts::{idle, impersonation};
use crate::macro_support::boxed;
use crate::{Admin, Panel, PanelId, PanelUser, navigation};

// Inside Inertia's middleware, in this order: the navigation that the page shares, the maintenance page in place of a
// held request's route, and the CSRF check. One middleware, since each of a debug build's middlewares takes 30 KiB or
// more of the request's stack.
pub(crate) struct PageResponse<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for PageResponse<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let viewer = if takes_navigation(&request) {
                boxed(|| Viewer::of(&self.0, &request)).await?
            } else {
                None
            };
            if idle::has_ended(&request) {
                laravel::inertia::clear_history()?;
            }
            let impersonated = request
                .session()
                .is_ok_and(|session| impersonation::is_impersonating(&self.0, session));
            let is_visit = request.header("x-inertia").is_some();
            let response = match maintenance_page(&self.0, &request) {
                Some(page) => page,
                None => rendered(check_forgery(&self.0, request, next).await),
            };
            if misses_version(&response) {
                return refused(&self.0, is_visit);
            }
            // The challenge page of Laravel's own second factor is the application's.
            if is_visit
                && response.error().is_some_and(|error| error.is::<TwoFactorRequired>())
                && let Some(page) = response.headers().get("location").and_then(|url| url.to_str().ok())
            {
                return Ok(laravel::inertia::location(page)?.into_response());
            }
            // Inertia's middleware shares its props before `IdentifyTenant` runs, and a once prop's key is read before the
            // prop is computed. So the navigation, whose items and key follow the tenant, is shared once the route has
            // answered.
            if let Some(viewer) = viewer
                && !response.status().is_redirection()
            {
                boxed(|| navigation::share_once(&self.0, viewer.member(), impersonated)).await?;
            }
            Ok(response)
        })
    }
}
