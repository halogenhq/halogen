---
title: "Tenant boundaries"
description: Separate store membership, resource ownership and policies so each request reads and writes within its selected tenant.
type: explanation
related:
  - tenancy/tenant-pages
  - tenancy/domains
  - tenancy/billing
  - testing/tenancy
  - panels/multiple-panels
prerequisites:
  - panels
  - concepts/authorization
filament: Tenancy
---

A tenant is the store selected for a panel request. Membership decides whether the user can enter that store; ownership decides which records belong to it. Resource policies still decide the permitted operations.

## The request boundary

A tenant appears in the path, such as `/admin/audio/orders`, or in a configured host. After authentication and account gates, `IdentifyTenant` resolves it and checks membership. Missing and inaccessible tenants both return `404`.

The request keeps a typed key in hidden context and the tenant model in extensions. Application tenant middleware runs next, followed by any subscription gate. Generated resource queries then apply ownership before application query hooks and record policies.

## Record boundaries

Every model-backed resource declares ownership or explicit sharing. Direct ownership fills the tenant key during creation. Parent ownership follows an owned relation. Pivot ownership limits a record to selected stores. Record stores implement their own tenant boundary.

These restrictions cover list data, counts, lookups, actions, search, relations, exports and imports. A write that escapes ownership rolls back and returns `403`.

## Why it works this way

Filament's tenant workflow combines a selected tenant and resource scoping. Halogen makes ownership part of the typed resource declaration and refuses incomplete registration at boot. It doesn't install a global model scope: direct `Coupon::query()` remains an application query across all stores.

Use a resource's `scoped_query` or filter direct queries by the typed tenant key. This distinction matters in custom pages, widgets and badges as well as background work. Browser state is scoped per user and tenant so remembered queries don't carry between stores.

## Guides

- [Set up a tenant-aware panel](set-up.md)
- [Assign tenant ownership to records](ownership.md)
- [Switch, register and manage tenants](tenant-pages.md)
- [Serve tenants on their own domains](domains.md)
- [Require a tenant subscription](billing.md)

## Reference

- [Panel configuration](../panels/configuration.md#tenants)
- [Tenant API](https://docs.rs/halogen/latest/halogen/trait.Tenant.html)

Read [policies and record scopes](../concepts/authorization.md) before adding ownership. Test isolation with two stores and direct requests, including writes and relationship options.


## See also

- How-to: [Run several panels](../panels/multiple-panels.md)
- Explanation: [Security boundaries](../concepts/security.md)
- Testing: [Test tenant isolation](../testing/tenancy.md)
