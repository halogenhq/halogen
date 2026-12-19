---
title: "Set up a tenant-aware panel"
description: Register the tenant model and membership checks, choose tenant URL lookup and configure the landing destination.
type: how-to
related:
  - tenancy/ownership
  - tenancy/tenant-pages
  - tenancy/domains
  - testing/tenancy
prerequisites:
  - tenancy
  - concepts/authorization
filament: Tenancy
---

Give each store its own address inside the panel. A member opens a store once they pass [panel admission](../users-and-access/panel-access.md) and the store's [membership check](index.md).

## Define the tenant and membership

Set the route key on `Store` to `slug`. Its `users` relation uses the `store_user` pivot. Implement `Tenant` for the store and `HasTenants<Store>` for the user in the same module.

::include[../../../rust/examples/shop/docs/tenancy/src/set_up.rs#tenancy/set-up/1]{meta='title="src/models/store.rs"'}

`Tenant::name` gives the menu its text, and the optional `avatar_url` its logo. The optional `current_tenant_label` adds a line above the name, which reads in the request's locale, as a catalog's message does.

`tenants` lists the stores by name: every store for an admin, and for a staff member the stores whose users include them. `can_access_tenant` checks the same rule for the store of each request. An unknown store and a store outside the user's membership both answer `404`.

`default_tenant` takes the first store of that list. An override of it returns a store that the user can still open.

## Register the tenant model

Import `Store` beside `User`. In `panel()`, call `tenant::<Store>()` after the renderer.

::include[../../../rust/examples/shop/docs/tenancy/src/set_up.rs#tenancy/set-up/2]{meta='title="src/admin/mod.rs"'}

The panel serves its resources, dashboards, clusters, schema pages and custom pages under `{panel}/{tenant}`. Each resource over a model also declares [how the store owns its records](ownership.md).

## Choose the URL key

With the model above, the slug `audio` gives the address `/admin/audio`. To serve it at `/admin/store/audio`, keep the imports and use this `panel()`.

::include[../../../rust/examples/shop/docs/tenancy/src/set_up.rs#tenancy/set-up/3]{meta='title="src/admin/mod.rs"'}

`tenant_slug_attribute(Store::slug)` names the column that the model's route key uses, and could name another column of `Store`. `tenant_route_prefix("store")` puts a fixed segment before it. [Domain routing](domains.md) uses the model's route key and takes neither.

## Choose where members land

The panel's root takes the user to their default store, and so does a login without an intended destination. A dashboard or `home_url_with` gives the store its home.

A user without a store can open an authorized [tenant registration page](tenant-pages.md#register-a-store). Without one, the panel answers `403` with the `tenancy.waiting` message.

Login, sign-up, verification, second-factor challenges, password confirmation, impersonation and the user's broadcast channels stay at the panel's root, as do the application's endpoints that `routes` and `authenticated_routes` add. A profile link inside a store keeps the store.

## Read the selected store

Application code loads the store through a helper of its own. Import `crate::models::Store` in the helper's module: the async `current_store` reads the typed primary key and calls `Store::find`, and answers `404` when the row is gone.

::include[../../../rust/examples/shop/docs/tenancy/src/set_up.rs#tenancy/set-up/4]{meta='title="src/models/store.rs"'}

A handler also reads `request.extension::<Store>()`. Once the panel has identified the store, two functions read its key, in `tenant_middleware`, a handler, or a job that the request dispatched:

| Function | Names | Without a store |
|---|---|---|
| `halogen::tenancy::key::<Store>()` | The tenant model, whose key type it returns | An error, as on account routes, and when the tenant isn't a `Store` |
| `halogen::tenancy::key_as::<i64>()` | The key's type alone, for code that doesn't know the tenant model, such as a plugin's | `None`, and when the key doesn't decode as that type |

Both read the same key. Use `key` in the application, where the compiler checks the model, and `key_as` where nothing names `Store`. A job carries the key as JSON, so `key_as` takes the type that it decodes into, here `i64` for the ID.

## Check registration failures

The boot check refuses tenant settings without a tenant model, a lookup column of another model, and guest access on a panel with tenants.

Test the default redirect, an account without a store, an unknown slug and a store that the user can't open.

## See also

- **How-to** [Assign record ownership](ownership.md)
- **How-to** [Switch and manage tenants](tenant-pages.md)
- **Testing** [Test tenant isolation](../testing/tenancy.md)
