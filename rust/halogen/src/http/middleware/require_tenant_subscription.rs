use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use super::{is_session_read_only, whole_page};
use crate::page::{SubPage, relation_slug};
use crate::panel::AnyPanel;
use crate::schema::Status;
use crate::tenancy::PARENT;
use crate::{Admin, Notification, Panel, PanelId, PanelUser, Resource};

// Every resource that the route reaches counts, such as a relation manager's related one, whatever the route's own
// says.
pub(crate) struct RequireTenantSubscription<U, P: PanelId = Admin> {
    panel: Panel<U, P>,
    is_resource: bool,
}

impl<U, P: PanelId> RequireTenantSubscription<U, P> {
    pub(crate) fn route(panel: Panel<U, P>) -> Self {
        Self {
            panel,
            is_resource: false,
        }
    }

    pub(crate) fn resources(panel: Panel<U, P>) -> Self {
        Self {
            panel,
            is_resource: true,
        }
    }
}

impl<U: PanelUser, P: PanelId> Middleware for RequireTenantSubscription<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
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
            if let Some(page) = whole_page(&request) {
                return Ok(laravel::inertia::location(page)?.into_response());
            }
            if request.expects_json() || is_session_read_only(&request) {
                return Err(laravel::abort_with(402, message));
            }
            Notification::new(message).status(Status::Warning).send()?;
            Ok(Redirect::to(panel.url(&billing_path)).status(303).into_response())
        })
    }
}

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
