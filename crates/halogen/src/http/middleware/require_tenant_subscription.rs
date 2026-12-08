use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use crate::http::PanelUser;
use crate::schema::Status;
use crate::{Admin, Notification, Panel, PanelId};

/// Keeps a tenant whose subscription the panel's
/// [`BillingProvider`](crate::tenancy::BillingProvider) doesn't confirm out of the routes that need
/// one, under [`requires_tenant_subscription`](Panel::requires_tenant_subscription), or of a
/// resource's or a page's that requires it on its own. It runs after
/// [`IdentifyTenant`](super::IdentifyTenant), which found the tenant.
///
/// The request never reaches its handler, so a write runs nothing. An Inertia visit, or any request
/// from the browser, gets a `303` to the tenant's billing page with a toast that says why, and a
/// request that expects JSON gets a `402`. The panel puts it on every route under a tenant but the
/// billing page, the logout, the user's account and profile, the tenant's profile and the tenant
/// menu's actions.
pub struct RequireTenantSubscription<U, P: PanelId = Admin> {
    panel: Panel<U, P>,
    /// Whether the route is a resource's, whose own requirement the middleware reads from the route's
    /// `{resource}`.
    is_resource: bool,
}

impl<U, P: PanelId> RequireTenantSubscription<U, P> {
    /// The middleware of a route that needs the tenant's subscription.
    pub(crate) fn route(panel: Panel<U, P>) -> Self {
        Self {
            panel,
            is_resource: false,
        }
    }

    /// The middleware of the resources' routes, which needs the tenant's subscription when the
    /// route's resource requires it, or the panel does and the resource doesn't say otherwise.
    pub(crate) fn resources(panel: Panel<U, P>) -> Self {
        Self {
            panel,
            is_resource: true,
        }
    }
}

impl<U: PanelUser, P: PanelId> Middleware for RequireTenantSubscription<U, P> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let panel = &self.panel;
        let (Some(billing), Some(billing_path)) = (&panel.tenancy.billing, panel.tenancy.billing_path()) else {
            return Ok(next.run(request).await);
        };
        if self.is_resource {
            let resource = request
                .current_route()
                .and_then(|route| route.param("resource"))
                .and_then(|slug| panel.find(slug).ok());
            let required = resource
                .and_then(|resource| resource.requires_tenant_subscription())
                .unwrap_or(panel.tenancy.requires_subscription);
            if !required {
                return Ok(next.run(request).await);
            }
        }
        if billing.is_subscribed(&request).await? {
            return Ok(next.run(request).await);
        }
        let tenant = crate::tenancy::current()
            .map(|current| current.name)
            .unwrap_or_default();
        let message = panel.trans("tenancy.billing.unsubscribed", &[("tenant", &tenant)]);
        if request.expects_json() {
            return Err(laravel::abort_with(402, message));
        }
        Notification::new(message).status(Status::Warning).send()?;
        Ok(Redirect::to(panel.url(&billing_path)).status(303).into_response())
    }
}
