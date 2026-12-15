use std::any::TypeId;
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::http::header::LOCATION;
use laravel::inertia;
use laravel::prelude::*;

use super::Tenant;
use crate::resource::BoxFuture;
use crate::{Panel, PanelId, PanelUser};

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

    fn billing<'a>(&'a self, request: &'a Request) -> BoxFuture<'a, Response> {
        self.0.billing(request)
    }
}

trait AnyBilling: Send + Sync {
    fn model(&self) -> (TypeId, &'static str);
    fn billing<'a>(&'a self, request: &'a Request) -> BoxFuture<'a, Response>;
    fn is_subscribed<'a>(&'a self, request: &'a Request) -> BoxFuture<'a, bool>;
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
