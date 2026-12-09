---
title: Require a subscription
description: Give each tenant a billing page from your own payment provider, and keep an unsubscribed tenant's pages and writes closed until it pays.
type: how-to
related:
  - panels/tenancy
  - panels/tenant-pages
  - resources/resource-attribute
  - testing/tenancy
  - panels/middleware
prerequisites:
  - panels/tenancy
filament: Billing
---

Bill each tenant through the payment service you already use: a billing page per tenant, and pages and writes that wait for an active subscription.

Before you start: give the panel tenants, as [Multi-tenancy](tenancy.md) does with Shop's `Store`.

## Write a billing provider

Halogen bundles no payment client. You implement `halogen::BillingProvider<T>` over whatever records your subscriptions, usually a table that your payment service's webhooks keep, and the panel does the rest the same way for every provider. Picture Shop as a platform that rents stores to merchants, each paying for its own:

```rust,standalone_crate {title="src/billing.rs"}
# use app::*;
# use halogen::{HasTenants, Tenant};
# #[model(route_key = "slug")]
# pub struct Store {
#     pub id: i64,
#     pub name: String,
#     pub slug: String,
# }
# halogen::columns!(Store);
# impl Tenant for Store {
#     fn name(&self) -> String {
#         self.name.clone()
#     }
# }
# impl HasTenants<Store> for User {
#     async fn tenants(&self) -> laravel::Result<Vec<Store>> {
#         Store::query().get().await
#     }
#     async fn can_access_tenant(&self, _store: &Store) -> laravel::Result<bool> {
#         Ok(true)
#     }
# }
use halogen::{BillingProvider, Panel};
use halogen_react::React;
use laravel::http::{Redirect, Request, Response};
use laravel::model::model;
use laravel::prelude::IntoResponse;
use laravel::time::Timestamp;

use crate::models::User;
use crate::policies::AdminPolicy;

/// A store's paid period, which the payment service's webhook writes.
#[model]
pub struct Subscription {
    pub id: i64,
    pub store_id: i64,
    pub ends_at: Timestamp,
}

halogen::columns!(Subscription);

/// The stores' billing: their subscriptions, and the payment service's portal.
pub struct Subscriptions;

impl BillingProvider<Store> for Subscriptions {
    async fn billing(&self, store: &Store, _request: &Request) -> laravel::Result<Response> {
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

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .tenant::<Store>()
        .tenant_billing_provider(Subscriptions)
        .requires_tenant_subscription()
}
# fn main() {}
```

`tenant_billing_provider(Subscriptions)` adds the tenant's billing page at `{panel}/{tenant}/billing`, as `/admin/audio/billing`, and the **Billing** item of the [tenant menu](tenant-pages.md#switch-tenants-from-the-tenant-menu). The page answers whatever the provider's `billing` returns for the store: a redirect to the payment service's portal, or a page of your own. An Inertia visit that the provider redirects follows with a full page load, through `inertia::location`, since a portal is no page of the panel.

`tenant_billing_route_slug("plan")` moves the page to another slug, one path segment of letters, digits, `-` and `_`.

## Require a subscription

`requires_tenant_subscription()` asks the provider's `is_subscribed` before every page and write under a tenant, as Filament's `requiresTenantSubscription` does. A store that isn't subscribed:

- gets a `303` to its billing page from a visit or a form's write, with a warning toast in the words of the panel's `tenancy.billing.unsubscribed` message;
- gets a `402` from a request that expects JSON, such as a field's options;
- never reaches the page's or the write's handler, so a write writes nothing.

The billing page, the logout, the user's profile, the tenant's profile and the tenant menu's actions stay open, so a store can always reach its billing and its users their own account. The check runs after `IdentifyTenant` and after your `tenant_middleware` (see [Add middleware and change requests](middleware.md)).

Filament has its provider return a middleware of the application's own. Halogen owns the middleware, `RequireTenantSubscription`, and asks the provider a typed question, so the redirect, the routes that stay open and the handling of Inertia are the same for every provider.

## Keep some pages open

A resource or a page says otherwise for itself. `requires_tenant_subscription = false` keeps it open under a panel that requires a subscription, and `= true` requires one under a panel that doesn't, as Filament's `isTenantSubscriptionRequired()`. A store whose plan lapsed still reads the shared catalog:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Category, CategoryPolicy};
#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    without_tenant_scope,
    requires_tenant_subscription = false, // [!code ++]
    simple,
    record_title_attribute = Category::name
)]
impl CategoryResource {
#     fn form(form: Form<Category>) -> Form<Category> {
#         form.components((TextInput::new(Category::name).required(),))
#     }
#     fn table(table: Table<Category>) -> Table<Category> {
#         table.columns((TextColumn::new(Category::name),))
#     }
    // The form and the table stay as they are.
}
# fn main() {}
```

A schema page takes the same argument, `#[halogen::page(.., requires_tenant_subscription = false)]`. A custom page sets `const REQUIRES_TENANT_SUBSCRIPTION: Option<bool> = Some(false)`. A [record page](../resources/record-pages.md) needs what its resource needs, and a resource over a [record store](../resources/record-stores.md) says it the same way.

## What the boot check refuses

The panel fails to boot when:

- a billing provider comes without `tenant::<T>()`;
- the provider bills another model than the panel's tenants:

  ```text
  its billing provider bills `Team`, not its tenants' `Store`
  ```

- the billing page's slug is a resource's or a page's:

  ```text
  its billing page is at `billing` under a tenant, which a resource or a page takes too: give the one or the other another slug, as with `tenant_billing_route_slug`
  ```

- the panel, a resource or a page says whether a subscription is required, and no provider could confirm it:

  ```text
  the panel says whether a tenant's subscription is required, which no billing provider confirms: add one with `.tenant_billing_provider(provider)`
  ```

## Test it

A test gives the provider a subscription row, or none, and visits a page under the tenant. An unsubscribed store's visit redirects to its billing page, and its write changes nothing. [Test tenant isolation](../testing/tenancy.md) shows how a test sends requests under a tenant.

## See also

- How-to: [Multi-tenancy](tenancy.md)
- How-to: [Tenant switching, registration and profile](tenant-pages.md)
- Reference: [`#[halogen::resource]`](../resources/resource-attribute.md)
- Testing: [Test tenant isolation](../testing/tenancy.md)
