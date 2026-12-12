use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use crate::http::PanelUser;
use crate::page::{SubPage, relation_slug};
use crate::panel::AnyPanel;
use crate::schema::Status;
use crate::tenancy::PARENT;
use crate::{Admin, Notification, Panel, PanelId, Resource};

/// Keeps a tenant whose subscription the panel's
/// [`BillingProvider`](crate::tenancy::BillingProvider) doesn't confirm out of the routes that need
/// one, under [`requires_tenant_subscription`](Panel::requires_tenant_subscription), or of a
/// resource's or a page's that requires it on its own. It runs after
/// [`IdentifyTenant`](super::IdentifyTenant), which found the tenant.
///
/// On a resource's route, the requirement of every resource that the route reaches counts: a nested
/// resource, a relation page's or a relation manager's related resource, and the related resources of
/// a form's options and option forms each keep an unsubscribed tenant out when they need the
/// subscription, whatever the route's own resource says.
///
/// The request never reaches its handler, so a write runs nothing. An Inertia visit, or any request
/// from the browser, gets a `303` to the tenant's billing page with a toast that says why, and a
/// request that expects JSON gets a `402`. The panel puts it on every route under a tenant but the
/// billing page, the logout, the user's account and profile, the tenant's profile and the tenant
/// menu's actions.
pub(crate) struct RequireTenantSubscription<U, P: PanelId = Admin> {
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
            let param = |name: &str| {
                request
                    .current_route()
                    .and_then(|route| route.param(name))
                    .map(str::to_owned)
            };
            let requires = panel.tenancy.requires_subscription;
            let required = reached(panel, param).map_or(requires, |reached| {
                reached.iter().any(|resource| {
                    resource
                        .tenancy()
                        .and_then(|tenancy| tenancy.requires_tenant_subscription())
                        .unwrap_or(requires)
                })
            });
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

/// The resources whose records a resource's route reaches, of which any that needs the tenant's
/// subscription keeps an unsubscribed tenant out: the route's `{resource}`, or under a parent record,
/// `{parent}` and the resource nested under it as `{resource}`, then under one of its records the
/// resource nested as `{page}`, or the related resource of the relation page `{page}` or of the
/// relation manager `{relation}`, and on the routes of its form's fields, `{field}`, the related
/// resources of its relationships, whose records their options and option forms read and write. None
/// when the panel has no resource at `{resource}`, whose route the panel's own requirement then gates.
fn reached<U: PanelUser>(panel: &AnyPanel<U>, param: impl Fn(&str) -> Option<String>) -> Option<Vec<&dyn Resource<U>>> {
    let (resource, mut reached) = match param(PARENT) {
        Some(parent) => {
            let parent = panel.find(&parent).ok()?;
            let nested = panel.find_nested(&**parent, &param("resource")?)?;
            (nested, vec![&**parent, &**nested])
        }
        None => {
            let resource = panel.find(&param("resource")?).ok()?;
            (resource, vec![&**resource])
        }
    };
    let related = |relationship: &str| {
        resource
            .schema()
            .relation_managers()
            .iter()
            .find(|registered| registered.manager().relationship() == relationship)
            .and_then(|registered| panel.resource_of(registered.manager().related_model()))
    };
    if let Some(page) = param("page") {
        let relation = resource
            .navigation()
            .sub_navigation()
            .iter()
            .find_map(|sub_page| match sub_page.kind() {
                SubPage::Relation(manager) if relation_slug(manager.manager().relationship()) == page => {
                    panel.resource_of(manager.manager().related_model())
                }
                _ => None,
            });
        reached.extend(
            relation
                .or_else(|| panel.find_nested(&**resource, &page))
                .map(|found| &**found),
        );
    }
    if let Some(relation) = param("relation") {
        reached.extend(related(&relation).map(|found| &**found));
    }
    if param("field").is_some() {
        reached.extend(panel.related_resources(&**resource).into_iter().map(|(_, found)| found));
    }
    Some(reached)
}
