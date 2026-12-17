use std::marker::PhantomData;

use halogen::{PageStore, Tenant};

use crate::Settings;
use crate::stored::{self, Scope};

/// The application's group of settings `S` as a schema page's store:
/// `#[halogen::page(store = Store<PaymentSettings>)]`. The page's form starts from the stored group, and
/// its save writes it, after a check of the group's revision, so that a save that another overtook merges
/// in the form rather than overwriting it.
pub struct Store<S>(PhantomData<fn() -> S>);

impl<S: Settings, U: Sync + 'static> PageStore<U> for Store<S> {
    type Data = S;

    async fn mount(_user: &U) -> laravel::Result<Option<S>> {
        S::load().await.map(Some)
    }

    async fn version(_user: &U) -> laravel::Result<Option<String>> {
        stored::version(S::GROUP, Scope::application()).await
    }

    async fn save(_user: &U, group: S) -> laravel::Result<()> {
        group.save().await
    }
}

/// The group of settings `S` of the panel's tenant `T` as a schema page's store, so that each tenant has
/// values of its own: `#[halogen::page(store = TenantStore<PublicationSettings, Publication>)]`. A tenant's
/// group starts from the struct's `Default`, whatever the application's group holds.
pub struct TenantStore<S, T>(PhantomData<fn() -> (S, T)>);

impl<S: Settings, T: Tenant, U: Sync + 'static> PageStore<U> for TenantStore<S, T> {
    type Data = S;

    async fn mount(_user: &U) -> laravel::Result<Option<S>> {
        stored::load(S::GROUP, scope::<T>()?).await.map(Some)
    }

    async fn version(_user: &U) -> laravel::Result<Option<String>> {
        stored::version(S::GROUP, scope::<T>()?).await
    }

    async fn save(_user: &U, group: S) -> laravel::Result<()> {
        stored::save(S::GROUP, scope::<T>()?, &group).await
    }
}

fn scope<T: Tenant>() -> laravel::Result<Scope> {
    Ok(Scope::tenant_key(serde_json::to_value(halogen::tenancy::key::<T>()?)?))
}
