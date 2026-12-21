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

Require a store subscription for protected work while leaving a route to the billing portal. Start with a [tenant panel](set-up.md) and subscription records maintained by your payment integration.

## Implement the billing adapter

Implement `BillingProvider<Store>` on `Subscriptions`. The async `billing` method receives the store and request and returns a redirect response. The portal URL uses the store slug.

::include[../../../rust/examples/shop/src/billing.rs#tenancy/billing/1]{meta='title="src/billing.rs"'}

`is_subscribed` checks for a `Subscription` with the store's ID and an end time later than the current timestamp. Your integration keeps these rows up to date.

Import `crate::billing::Subscriptions` in the panel module. Register the provider after `tenant::<Store>()` and call `requires_tenant_subscription()` to apply the check by default.

::include[../../../rust/examples/shop/docs/tenancy/src/billing.rs#tenancy/billing/2]{meta='title="src/admin/mod.rs"'}

The [tenant menu](tenant-pages.md#switch-tenants-from-the-tenant-menu) links **Billing** to `{panel}/{tenant}/billing`. Change the last segment with `tenant_billing_route_slug`. Inertia follows the portal redirect with a full document visit.

## Refuse unsubscribed operations

`RequireTenantSubscription` runs after tenant identification and your tenant middleware. For an unsubscribed store, a browser request gets a `303` redirect to billing with a warning toast. JSON requests get `402`. The protected handler never runs.

Billing, logout, account routes, the user and store profiles and tenant menu actions remain available under their own policies. Subscribed stores still require membership and resource authorization.

## Override a resource or page

Keep Categories open to unsubscribed stores with `requires_tenant_subscription = false`. The simple resource also declares `without_tenant_scope` to share category records across stores. Its form and table both use `Category::name`.

::include[../../../rust/examples/shop/docs/tenancy/src/billing.rs#tenancy/billing/3]{meta='title="src/admin/resources/categories.rs"'}

Set the argument to `true` to require a subscription when the panel default leaves access open. Schema pages take the same argument. Custom pages set `REQUIRES_TENANT_SUBSCRIPTION`. Record pages follow their resource.

Related resources apply their own requirements to relation managers, nested resources and relationship options. Opening the containing page doesn't grant access to a restricted related resource.

## Check provider registration

At boot, Halogen compares the provider's tenant model with the panel's and names both on mismatch. Give the billing route a segment distinct from resource and page slugs. Every explicit subscription setting needs a provider, including a resource exemption.

## Test the boundary

Exercise the same operation for a subscribed store and an unsubscribed one. Check the browser redirect and the JSON status. Confirm that a denied write leaves the record unchanged and that billing stays reachable. Test related options separately when their subscription rule differs.

## See also

- **Explanation** [Tenant boundaries](index.md)
- **Reference** [Resource definition](../../resources/definition.md)
- **Testing** [Test tenant isolation](../testing/tenancy.md)
