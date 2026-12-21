//#region users-and-access/tenant-pages/billing-1
use halogen::BillingProvider;
use laravel::http::{Redirect, Request, Response};
use laravel::prelude::IntoResponse;
use laravel::time::Timestamp;

use crate::models::{Store, Subscription};

/// The stores' billing: their subscriptions, and the payment service's portal.
pub struct Subscriptions;

impl BillingProvider<Store> for Subscriptions {
    async fn billing(
        &self,
        store: &Store,
        _request: &Request,
    ) -> laravel::Result<Response> {
        let portal = format!("https://billing.example.com/portal/{}", store.slug);
        Ok(Redirect::to(portal).into_response())
    }

    async fn is_subscribed(&self, store: &Store) -> laravel::Result<bool> {
        Subscription::query()
            .filter(Subscription::store_id.eq(store.id))
            .filter(Subscription::ends_at.gt(Timestamp::now()))
            .exists()
            .await
    }
}
//#endregion users-and-access/tenant-pages/billing-1
