use std::marker::PhantomData;

use halogen::{PageStore, Tenant};

use crate::Group;
use crate::stored::{self, Scope};

/// The application's group of settings `S` as a schema page's store:
/// `#[halogen::page(store = Store<PaymentSettings>)]`. The page's form starts from the group's row, and its
/// save writes it after a check of the row's revision, so that a save that another overtook merges in the
/// form rather than overwriting it.
///
/// Under a panel with tenants, this is still the application's group, which every tenant shares, so the
/// page's policy admits the application's own staff alone, never a tenant's admin.
pub struct Store<S>(PhantomData<fn() -> S>);

impl<S: Group, U: Sync + 'static> PageStore<U> for Store<S> {
    type Data = S;

    async fn mount(_user: &U) -> laravel::Result<Option<S>> {
        stored::mount(Scope::application()).await.map(Some)
    }

    async fn version(_user: &U) -> laravel::Result<Option<String>> {
        stored::version::<S>(Scope::application()).await
    }

    async fn save(_user: &U, group: S) -> laravel::Result<()> {
        stored::save(Scope::application(), &group).await
    }
}

/// The group of settings `S` of the panel's tenant `T` as a schema page's store, so that each tenant has
/// values of its own: `#[halogen::page(store = TenantStore::<PublicationSettings, Publication>)]`, whose
/// turbofish keeps the comma between the types inside the attribute's value. A tenant's group starts from
/// the struct's `Default`, whatever the application's group holds. A request under no tenant `T` is an
/// error, and reads and writes no group.
pub struct TenantStore<S, T>(PhantomData<fn() -> (S, T)>);

impl<S: Group, T: Tenant, U: Sync + 'static> PageStore<U> for TenantStore<S, T> {
    type Data = S;

    async fn mount(_user: &U) -> laravel::Result<Option<S>> {
        stored::mount(scope::<T>()?).await.map(Some)
    }

    async fn version(_user: &U) -> laravel::Result<Option<String>> {
        stored::version::<S>(scope::<T>()?).await
    }

    async fn save(_user: &U, group: S) -> laravel::Result<()> {
        stored::save(scope::<T>()?, &group).await
    }
}

fn scope<T: Tenant>() -> laravel::Result<Scope> {
    Ok(Scope::tenant_key(serde_json::to_value(halogen::tenancy::key::<T>()?)?))
}
