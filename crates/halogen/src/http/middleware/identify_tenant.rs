use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use crate::http::PanelUser;
use crate::{Admin, Panel, PanelId};

/// Finds the tenant of a panel with [`tenant`](Panel::tenant)s that the route's `{tenant}` names, in
/// its path or, with a [tenant domain](Panel::tenant_domain), in its host, as Filament's
/// `IdentifyTenant`: a tenant that doesn't exist, or that the user may not open, is a `404`, as if
/// it didn't exist. It keeps the tenant's key in the request's hidden context, which
/// [`halogen::tenancy::key`](crate::tenancy::key) reads and the jobs that the request dispatches
/// inherit, and the tenant in the request's extensions, for `request.extension::<T>()`.
///
/// It runs after [`Authenticate`](super::Authenticate) and the gates that lead to the user's account,
/// on every logged-in route of a panel with tenants. On a route without a tenant, such as the page
/// that registers one, it keeps how the panel routes its tenants alone, which
/// [`halogen::tenancy::url`](crate::tenancy::url) reads.
pub(crate) struct IdentifyTenant<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for IdentifyTenant<U, P> {
    async fn handle(&self, mut request: Request, next: Next) -> laravel::Result<Response> {
        let panel = &self.0;
        let Some(members) = panel.tenancy.members() else {
            return Ok(next.run(request).await);
        };
        panel.tenancy.routing(panel.root_url(""), &panel.path).enter();
        let has_tenant = request
            .current_route()
            .is_some_and(|route| route.param("tenant").is_some());
        if has_tenant {
            let user = request.user::<U>().await?.ok_or_else(|| laravel::abort(404))?;
            members.identify(&mut request, &user, panel.tenancy.attribute()).await?;
        }
        Ok(next.run(request).await)
    }
}
