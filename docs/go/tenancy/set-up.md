---
title: Set up a tenant-aware panel
description: Define store membership, use a slug in store addresses and read the selected store from the request.
type: how-to
related:
  - tenancy
  - tenancy/domains
  - tenancy/ownership
  - testing/tenancy
prerequisites:
  - tenancy
  - concepts/authorization
filament: Tenancy
---

Give each shop a home under `/shops`. Staff see their own stores in the switcher, and admins open any store. Start with [tenant boundaries](index.md) and the [panel access rule](../users-and-access/panel-access.md).

## Define the tenant and membership

Give `stores` a unique `slug`. The `store_user` join table pairs `store_id` and `user_id`, unique as a pair. Both membership methods run the same query, so a direct visit checks the same team as the menu.

::include[../../../go/examples/shop/models/store.go#tenancy/set-up/1]{meta='title="models/store.go"'}

`TenantName` gives the menu its text, and the optional `TenantAvatarURL` a logo. The optional `CurrentTenantLabel(ctx) string` adds a line above the name, which reads in the request's locale from `ctx`, as a catalog's message does. The user's `Tenants` method orders the choices, and Halogen calls `CanAccessTenant` on each request under a store, a bookmarked address included.

## Register the tenant model

List the panel beside the renderer in `bootstrap.Options`. Shop's own admin panel stays at `/admin`.

::include[../../../go/examples/shop/docs/tenancy/set-up/admin/panel.go#tenancy/set-up/2]{meta='title="admin/panel.go"'}

Dashboards, pages, clusters and resources sit under `/shops/{tenant}`. Each model resource that you add declares `TenantOwnershipRelationship` or `WithoutTenantScope`.

## Choose the URL key

The panel looks a store up by the model's route key, here `slug`. A fixed segment before the key keeps store addresses apart from the panel's other routes. This variant names the lookup column and serves Audio at `/shops/store/audio`.

::include[../../../go/examples/shop/docs/tenancy/set-up/admin/panel.go#tenancy/set-up/3]{meta='title="admin/panel.go"'}

`TenantSlugAttribute` takes a pointer into the tenant model. Both path settings need `Tenant`, and a [tenant domain](domains.md) always uses the model's route key.

## Choose where members land

The panel's root leads to the first store of `Tenants`. `DefaultTenant(ctx context.Context) (*Store, error)` on the user prefers another store, and a nil store falls back to the list. Halogen checks the chosen membership before it redirects. `HomeURLFunc` chooses a destination inside the store.

A member without a store reaches the page that `TenantRegistration` registers, when its access rule allows it, and the panel answers `403` otherwise. Login, account registration, verification and authentication challenges stay outside the store, and a page under a store links back to the member's profile.

## Read the selected store

Read the primary key in its Go type, even where the address names the store by its slug. This helper returns an error when the request has no store key.

::include[../../../go/examples/shop/models/current_store.go#tenancy/set-up/4]{meta='title="models/current_store.go"'}

Call it in `TenantMiddleware`, a handler under the store, or a job that the request dispatched, which inherits the tenant context. Check `tenancy.Key`'s second result before you use the key: it reports false without a store, as on account routes, and when the key doesn't decode as the type that you name.

`tenancy.Key` names the key's type alone, never the tenant model, so code that doesn't know `Store`, such as a plugin's, reads the same key the same way. A job carries the key as JSON, so name the type that it decodes into, here `int64` for the ID.

## Check registration failures

Registration checks the membership interface on the user and the name on the tenant. A user type without the membership methods, for example, gives this diagnostic:

```text
halogen: the shops panel: its users belong to no tenants: implement tenancy.HasTenants[Store] on User, with Tenants and CanAccessTenant
```

The panel also refuses guest access with tenants, a lookup field of another model and a route prefix without tenants. Test the root before and after a membership, then request another store directly and expect `404`.

## See also

- How-to: [Serve tenants on their own domains](domains.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Testing: [Test authorization](../testing/authorization.md)
