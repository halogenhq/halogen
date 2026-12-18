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

Give each shop a home under `/shops`. Staff see their own stores in the switcher. Admins can open any store. Start with [tenant boundaries](index.md) and the [panel access rule](../users-and-access/panel-access.md).

## Define the tenant and membership

Give `stores` a unique `slug`. The `store_user` join table pairs `store_id` and `user_id`, with a unique constraint on the pair. Both membership methods use the same query so a direct visit checks the same team as the menu.

::include[../../../go/examples/shop/models/store.go#tenancy/set-up/1]{meta='title="models/store.go"'}

`TenantName` supplies the menu text. The optional `TenantAvatarURL` supplies a logo and `CurrentTenantLabel(ctx) string` adds a line above the name, which reads in the request's locale from `ctx`, as a catalog's message does. The user's `Tenants` method sets the order of the choices. Halogen calls `CanAccessTenant` on each tenant request, including a bookmarked address.

## Register the tenant model

List the panel alongside the renderer in `bootstrap.Options`. Shop's ordinary admin panel can stay at `/admin`.

::include[../../../go/examples/shop/docs/tenancy/set-up/admin/panel.go#tenancy/set-up/2]{meta='title="admin/panel.go"'}

Dashboards, pages, clusters and resources sit under `/shops/{tenant}`. Declare `TenantOwnershipRelationship` or `WithoutTenantScope` on each model resource you add.

## Choose the URL key

By default the panel looks up the model's route key, here `slug`. To separate store addresses from other panel routes, put a fixed segment before the key. This variant makes the lookup column explicit and serves Audio at `/shops/store/audio`.

::include[../../../go/examples/shop/docs/tenancy/set-up/admin/panel.go#tenancy/set-up/3]{meta='title="admin/panel.go"'}

`TenantSlugAttribute` takes a pointer into the tenant model. Both path settings require `Tenant`. A [tenant domain](domains.md) always uses the model's route key.

## Choose where members land

The panel root leads to the first store in `Tenants`. Implement `DefaultTenant(ctx context.Context) (*Store, error)` on the user to prefer another store. A nil store falls back to the list. Halogen checks the chosen membership before redirecting. Use `HomeURLFunc` to choose a destination inside the store.

A member without a store reaches the page registered with `TenantRegistration` if its access rule allows it. Otherwise the panel returns `403`. Login, account registration, verification and authentication challenges stay outside the store. Tenant pages can link back to the member's profile.

## Read the selected store

Read the primary key using its Go type, even when the address uses a slug. This helper returns an error if the request has no store key.

::include[../../../go/examples/shop/models/current_store.go#tenancy/set-up/4]{meta='title="models/current_store.go"'}

Call it in `TenantMiddleware`, a handler under the store or a job that the request dispatched, which inherits the tenant context. Check `tenancy.Key`'s second result before using the key: it reports false without a store, as on account routes, and when the key doesn't decode as the type that you name.

`tenancy.Key` names the key's type alone, never the tenant model, so code that doesn't know `Store`, such as a plugin's, reads the same key the same way. A job carries the key as JSON, so name the type that it decodes into, here `int64` for the ID.

## Check registration failures

Registration checks the membership interface on the user and the name on the tenant. For example, a missing membership implementation gives the following diagnostic.

```text
halogen: the shops panel: its users belong to no tenants: implement tenancy.HasTenants[Store] on User, with Tenants and CanAccessTenant
```

The panel also refuses guest access with tenants, a lookup field from another model and a route prefix without tenants. Test the root before and after adding a membership, then request a different store directly and expect `404`.

## See also

- How-to: [Serve tenants on their own domains](domains.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Testing: [Test authorization](../testing/authorization.md)
