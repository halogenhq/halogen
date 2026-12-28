use std::any::TypeId;
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::http::header::LOCATION;
use laravel::inertia;
use laravel::prelude::*;
use laravel::routing::RouteModel;

use super::{Identified, Tenant};
use crate::panel::AnyPanel;
use crate::resource::{BoxFuture, parse_key};
use crate::{Panel, PanelId, PanelUser, Resource};

/// The tenants' billing, which [`Panel::tenant_billing_provider`](crate::Panel::tenant_billing_provider)
/// adds to a panel with tenants of the type `T`: the page that `{panel}/{tenant}/billing` answers,
/// and whether a tenant is subscribed, which
/// [`requires_tenant_subscription`](crate::Panel::requires_tenant_subscription) asks before the
/// tenant's pages and writes. A provider over the host's own subscriptions:
///
/// ```ignore
/// pub struct Subscriptions;
///
/// impl BillingProvider<Publication> for Subscriptions {
///     async fn billing(&self, publication: &Publication, _request: &Request) -> laravel::Result<Response> {
///         Ok(Redirect::to(format!("https://billing.example.com/portal/{}", publication.id)).into_response())
///     }
///
///     async fn is_subscribed(&self, publication: &Publication) -> laravel::Result<bool> {
///         Subscription::query()
///             .filter(Subscription::publication_id.eq(publication.id))
///             .filter(Subscription::ends_at.gt(Timestamp::now()))
///             .exists()
///             .await
///     }
/// }
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't bill the tenants of `{T}`",
    label = "no `impl halogen::BillingProvider<{T}>` for this type",
    note = "implement `halogen::BillingProvider<{T}>` for `{Self}` with `billing` and `is_subscribed`"
)]
pub trait BillingProvider<T: Tenant>: Send + Sync + 'static {
    /// The billing page of `tenant`: a redirect to the provider's portal, which an Inertia visit
    /// follows with a full page load, or a page of the host's.
    fn billing(&self, tenant: &T, request: &Request) -> impl Future<Output = laravel::Result<Response>> + Send;

    /// Whether `tenant` is subscribed, which opens its pages under a panel that requires it.
    fn is_subscribed(&self, tenant: &T) -> impl Future<Output = laravel::Result<bool>> + Send;
}

pub(crate) const ROUTE_SLUG: &str = "billing";

#[derive(Clone)]
pub(crate) struct TenantBilling(Arc<dyn AnyBilling>);

impl TenantBilling {
    pub(crate) fn new<T: Tenant, B: BillingProvider<T>>(provider: B) -> Self {
        Self(Arc::new(Provided(provider, PhantomData::<fn() -> T>)))
    }

    pub(crate) fn model(&self) -> (TypeId, &'static str) {
        self.0.model()
    }

    pub(crate) fn is_subscribed<'a>(&'a self, request: &'a Request) -> BoxFuture<'a, bool> {
        self.0.is_subscribed(request)
    }

    // Whether the context's tenant is, for a call or a run that no tenant's route binds. Asked once for each request.
    async fn is_current_subscribed(&self, tenant: &Identified) -> laravel::Result<bool> {
        let id = ("halogen.is_subscribed", tenant.id());
        crate::http::memo::once_borrowed(id, self.0.is_current_subscribed()).await
    }

    fn billing<'a>(&'a self, request: &'a Request) -> BoxFuture<'a, Response> {
        self.0.billing(request)
    }
}

impl<U: Send + Sync + 'static> AnyPanel<U> {
    /// Whether one of `reached`, the resources that a page or a call reaches, needs the tenant's subscription.
    pub(crate) fn needs_subscription(&self, reached: &[&dyn Resource<U>]) -> bool {
        let requires = self.tenancy.requires_subscription;
        reached.iter().any(|resource| {
            resource
                .tenancy()
                .and_then(|tenancy| tenancy.requires_tenant_subscription())
                .unwrap_or(requires)
        })
    }

    /// The resource that the relation manager of `relationship` in `resource` links the records of.
    pub(crate) fn related_by(&self, resource: &dyn Resource<U>, relationship: &str) -> Option<&Arc<dyn Resource<U>>> {
        resource
            .schema()
            .relation_managers()
            .iter()
            .find(|registered| registered.manager().relationship() == relationship)
            .and_then(|registered| self.resource_of(registered.manager().related_model()))
    }

    /// Why the context's tenant gets no answer from what needs a subscription, or none when it is subscribed.
    pub(crate) async fn unsubscribed(&self) -> laravel::Result<Option<String>> {
        let (Some(billing), Some(tenant)) = (&self.tenancy.billing, Identified::current()) else {
            return Ok(None);
        };
        if billing.is_current_subscribed(&tenant).await? {
            return Ok(None);
        }
        Ok(Some(self.unsubscribed_message()))
    }

    /// Lets a select or a filter offer `user` the records of `related`: they may list them, and the context's tenant has
    /// the subscription that they need, whatever the resource that offers them needs.
    pub(crate) async fn authorize_offered(&self, user: &U, related: &dyn Resource<U>) -> laravel::Result<()> {
        if !related.authorization().can_view_any(Some(user)).await? {
            return Err(laravel::abort(403));
        }
        match self.refused_offer(related).await? {
            Some(message) => Err(laravel::abort_with(402, message)),
            None => Ok(()),
        }
    }

    /// Why the context's tenant is offered no record of `related`, or none when it needs no subscription for them.
    pub(crate) async fn refused_offer(&self, related: &dyn Resource<U>) -> laravel::Result<Option<String>> {
        if self.needs_subscription(&[related]) {
            return self.unsubscribed().await;
        }
        Ok(None)
    }

    pub(crate) fn unsubscribed_message(&self) -> String {
        let tenant = super::current().map(|current| current.name).unwrap_or_default();
        self.trans("tenancy.billing.unsubscribed", &[("tenant", &tenant)])
    }
}

trait AnyBilling: Send + Sync {
    fn model(&self) -> (TypeId, &'static str);
    fn billing<'a>(&'a self, request: &'a Request) -> BoxFuture<'a, Response>;
    fn is_subscribed<'a>(&'a self, request: &'a Request) -> BoxFuture<'a, bool>;
    fn is_current_subscribed(&self) -> BoxFuture<'_, bool>;
}

struct Provided<T, B>(B, PhantomData<fn() -> T>);

impl<T: Tenant, B: BillingProvider<T>> Provided<T, B> {
    fn tenant(request: &Request) -> laravel::Result<&T> {
        request.extension::<T>().ok_or_else(|| laravel::abort(404))
    }
}

impl<T: Tenant, B: BillingProvider<T>> AnyBilling for Provided<T, B> {
    fn model(&self) -> (TypeId, &'static str) {
        (TypeId::of::<T>(), crate::boot::short_name::<T>())
    }

    fn billing<'a>(&'a self, request: &'a Request) -> BoxFuture<'a, Response> {
        Box::pin(async move { self.0.billing(Self::tenant(request)?, request).await })
    }

    fn is_subscribed<'a>(&'a self, request: &'a Request) -> BoxFuture<'a, bool> {
        Box::pin(async move { self.0.is_subscribed(Self::tenant(request)?).await })
    }

    fn is_current_subscribed(&self) -> BoxFuture<'_, bool> {
        Box::pin(async move {
            let current = super::current().ok_or_else(|| laravel::abort(404))?;
            let route_key = current.route_key.unwrap_or(current.segment);
            let tenant = <T as RouteModel>::find(parse_key(&route_key)?)
                .await?
                .ok_or_else(|| laravel::abort(404))?;
            self.0.is_subscribed(&tenant).await
        })
    }
}

// A provider's portal is no page of the panel, so an Inertia visit gets a full page load.
pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(_user): Authenticated<U>,
    request: Request,
) -> laravel::Result<Response> {
    let billing = panel.tenancy.billing.as_ref().ok_or_else(|| laravel::abort(404))?;
    let response = billing.billing(&request).await?;
    let location = response
        .headers()
        .get(LOCATION)
        .and_then(|location| location.to_str().ok());
    match location {
        Some(location) if request.header("x-inertia").is_some() && response.status().is_redirection() => {
            Ok(inertia::location(location)?.into_response())
        }
        _ => Ok(response),
    }
}
