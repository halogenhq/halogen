---
title: Require a subscription
description: Add tenant billing through your payment provider and require subscriptions for selected pages and writes.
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

Connect tenant billing to your payment provider and restrict subscribed pages and writes to paid stores.

Before you start: configure Shop's `Store` as a tenant using [Multi-tenancy](tenancy.md).

## Write a billing provider

Implement `BillingProvider<Store>` using your subscription data:

```rust,standalone_crate {title="src/billing.rs"}
# use app::*;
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
# fn main() {}
```

`billing` returns a portal redirect or your own billing response. `is_subscribed` answers whether the store's paid period remains active. Your payment integration keeps those rows accurate, for example through webhooks.

Register the provider on the panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# pub mod billing {
#     use app::*;
#     use halogen::BillingProvider;
#     use laravel::http::{Redirect, Request, Response};
#     use laravel::prelude::IntoResponse;
#     use laravel::time::Timestamp;
#
#     use crate::models::{Store, Subscription};
#
#     /// The stores' billing: their subscriptions, and the payment service's portal.
#     pub struct Subscriptions;
#
#     impl BillingProvider<Store> for Subscriptions {
#         async fn billing(
#             &self,
#             store: &Store,
#             _request: &Request,
#         ) -> laravel::Result<Response> {
#             let portal = format!("https://billing.example.com/portal/{}", store.slug);
#             Ok(Redirect::to(portal).into_response())
#         }
#
#         async fn is_subscribed(&self, store: &Store) -> laravel::Result<bool> {
#             Subscription::query()
#                 .filter(Subscription::store_id.eq(store.id))
#                 .filter(Subscription::ends_at.gt(Timestamp::now()))
#                 .exists()
#                 .await
#         }
#     }
# }
use halogen::Panel;
use halogen_react::React;

use crate::billing::Subscriptions;
use crate::models::{Store, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .tenant::<Store>()
        .tenant_billing_provider(Subscriptions)
        .requires_tenant_subscription()
}
# fn main() {}
```

The provider adds `{panel}/{tenant}/billing` and a **Billing** item in the [tenant menu](tenant-pages.md#switch-tenants-from-the-tenant-menu). An Inertia visit to a provider redirect uses `inertia::location` to load the destination in full. `tenant_billing_route_slug("plan")` changes the endpoint to another segment containing letters, digits, `-` or `_`.

## Require a subscription

`requires_tenant_subscription()` enables `RequireTenantSubscription` before tenant pages and writes. An unsubscribed browser request receives `303` to billing and a warning toast from `tenancy.billing.unsubscribed`. Requests expecting JSON receive `402`. The handler doesn't run, so refused writes change nothing.

Billing, logout, user account and profile, tenant profile and tenant menu actions stay accessible under their own policies. The check follows `IdentifyTenant` and your `tenant_middleware`; see [Add middleware and change requests](middleware.md).

## Keep some pages open

Override the requirement per resource with `requires_tenant_subscription = false`, or require one with `true`:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    without_tenant_scope,
    requires_tenant_subscription = false, // [!code ++]
    simple,
    record_title_attribute = Category::name
)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::name).required(),))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }
}
# fn main() {}
```

Schema pages use the same macro argument. Custom pages set `REQUIRES_TENANT_SUBSCRIPTION` to `Some(false)` or `Some(true)`. [Record pages](../resources/record-pages.md) follow their resource; [record-store resources](../resources/record-stores.md) declare the same override.

A request that reaches related resources must satisfy each resource's requirement. This includes nested resources, relation pages and managers, and relationship options. Exempting the containing resource doesn't open a related subscribed resource.

## What the boot check refuses

Billing requires a tenant model, and its provider must bill that model. A mismatch reports ``its billing provider bills `Team`, not its tenants' `Store` ``.

The billing slug must be distinct from resource and page slugs. A collision names the path and recommends `tenant_billing_route_slug`. Panel, resource or page subscription declarations require a provider, including declarations that opt out:

> the panel says whether a tenant's subscription is required, which no billing provider confirms: add one with `.tenant_billing_provider(provider)`

## Test it

Test one subscribed store and one without a valid subscription. Verify that the latter redirects to billing and that a refused write leaves its data unchanged. [Test tenant isolation](../testing/tenancy.md) sets up tenant requests.

## See also

- Reference: [`#[halogen::resource]`](../resources/resource-attribute.md)
- How-to: [Tenant switching, registration and profile](tenant-pages.md)
- Testing: [Test tenant isolation](../testing/tenancy.md)
