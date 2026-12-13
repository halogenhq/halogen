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

A billing provider implements `tenancy.BillingProvider[models.Store]`: `Billing` answers the store's billing page, and `IsSubscribed` reads the subscription from your application's data. Shop keeps its subscriptions in a `Subscription` model of its own:

::include[../../../go/examples/shop/docs/tenancy/billing/billing/subscriptions.go#tenancy/billing/1]{meta='title="billing/subscriptions.go"'}

`Billing` returns a response, such as a portal redirect. `IsSubscribed` answers from your application data. Your payment integration maintains that data; Halogen supplies the route and the request gate, and bundles no payment client.

Register the adapter and turn the requirement on:

::include[../../../go/examples/shop/docs/tenancy/billing/admin/panel.go#tenancy/billing/2]{meta='title="admin/panel.go"'}

The route is `{panel}/{tenant}/billing` and the tenant menu gets a **Billing** item. Inertia follows an external portal redirect with a full page load. `TenantBillingRouteSlug` changes the endpoint segment.

## Refuse unsubscribed operations

The requirement follows tenant identification and the application's `TenantMiddleware`. An unsubscribed browser request receives a `303` to billing with a warning toast. A JSON request receives a `402`. The page or write handler doesn't run.

Billing, logout, the user's profile, the tenant's profile and the tenant menu's actions remain reachable under their own policies. A subscription doesn't replace membership or resource authorization.

## Override a resource or page

::include[../../../go/examples/shop/docs/tenancy/billing/categories/categories.go#tenancy/billing/3]{meta='title="admin/categories.go"'}

A resource's `WithoutTenantSubscription` exempts it; its `RequiresTenantSubscription` requires a subscription even when the panel's default doesn't. Schema pages and custom pages take the same setters.

Each related resource also checks its requirement, including relation managers, nested resources and relationship options. Exempting the containing page doesn't open a subscribed related resource.

## Check provider registration

The boot requires the provider's model to be the panel's tenant model, and a `TenantBillingRouteSlug` that is one path segment. Any subscription requirement needs a provider:

```text
halogen: the shops panel: the panel says whether a tenant's subscription is required, which no billing provider confirms: add one with TenantBillingProvider
```

Fix the registration rather than duplicating subscription checks inside every handler.

## Test the boundary

Use subscribed and unsubscribed stores. Assert the browser redirect and the JSON `402`, verify that denied writes leave records unchanged, and confirm that billing remains reachable. Test related options independently when their resource's requirement differs from the containing resource.

## See also

- Explanation: [Tenant boundaries](index.md)
- How-to: [Switch, register and manage tenants](tenant-pages.md)
- How-to: [Add panel middleware](../panels/middleware.md)
- Explanation: [Testing a panel](../testing/index.md)
