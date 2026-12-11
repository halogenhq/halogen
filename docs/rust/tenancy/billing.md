---
title: "Require a tenant subscription"
description: Connect a tenant billing provider and apply subscription checks to protected pages, writes and related resources.
type: how-to
related:
  - tenancy
  - tenancy/tenant-pages
  - resources/definition
  - testing/tenancy
  - panels/middleware
prerequisites:
  - tenancy
filament: Billing
---

Require a store subscription before selected panel work while keeping its billing route reachable. Set up [tenants](set-up.md) and the application's subscription storage first.

## Implement the billing adapter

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

`BillingProvider<Store>::billing` returns a response, such as a portal redirect. `is_subscribed` answers from your application data. Your payment integration maintains that data; Halogen supplies the route and request gate.

Register the adapter and enable the default requirement:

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

The route is `{panel}/{tenant}/billing` and the tenant menu gets a **Billing** item. Inertia follows an external portal redirect through a full-page location response. `tenant_billing_route_slug` changes the endpoint segment.

## Refuse unsubscribed operations

`RequireTenantSubscription` follows tenant identification and application tenant middleware. An unsubscribed browser request receives `303` to billing with a warning toast. A JSON request receives `402`. The page or write handler doesn't run.

Billing, logout, account and profile routes, tenant profile and tenant-menu actions remain reachable under their own policies. A subscription doesn't replace membership or resource authorization.

## Override a resource or page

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

`requires_tenant_subscription = false` exempts the resource; `true` requires a subscription even when the panel default doesn't. Schema pages take the same argument. Custom pages set `REQUIRES_TENANT_SUBSCRIPTION`; record pages follow their resource.

Each related resource also checks its requirement, including relation managers, nested resources and relationship options. Exempting the containing page doesn't open a subscribed related resource.

## Check provider registration

Boot requires the provider's model to match the panel's tenant model. Its route must not collide with resources or pages. Any declared subscription requirement needs a provider, including an explicit exemption.

A provider mismatch names both models. A missing provider reports that no billing provider confirms the tenant's subscription. Fix the registration rather than duplicating subscription checks inside every handler.

## Test the boundary

Use subscribed and unsubscribed stores. Assert the browser redirect and JSON `402`, verify denied writes leave records unchanged, and confirm billing remains reachable. Test related options independently when their resource's requirement differs from the containing resource.


## See also

- Explanation: [Tenant boundaries](index.md)
- Reference: [Resource definition](../resources/definition.md)
- Testing: [Test tenant isolation](../testing/tenancy.md)
