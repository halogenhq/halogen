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

Give each store its own address inside the panel. A member can open a store only after passing [panel admission](../users-and-access/panel-access.md) and the store's [membership check](index.md).

## Define the tenant and membership

Set the route key on `Store` to `slug`. Its `users` relation uses the `store_user` pivot. Implement `Tenant` for the store and `HasTenants<Store>` for the user in the same module.

::include[../../../rust/examples/shop/docs/tenancy/src/set_up.rs#tenancy/set-up/1]{meta='title="src/models/store.rs"'}

`Tenant::name` supplies the menu text. `avatar_url` returns the optional logo. The optional `current_tenant_label` adds a line above the name, which reads in the request's locale, as a catalog's message does.

`tenants` orders stores by name. Admins see every store. Staff see stores whose users include their ID. `can_access_tenant` checks the same rule for the store in each request. An unknown store and a store outside the user's membership both return `404`.

By default, `default_tenant` takes the first store in that list. If you override it, return a store the user can still access.

## Register the tenant model

Import `Store` alongside `User`. In `panel()`, call `tenant::<Store>()` after selecting the renderer.

::include[../../../rust/examples/shop/docs/tenancy/src/set_up.rs#tenancy/set-up/2]{meta='title="src/admin/mod.rs"'}

The panel serves resources, dashboards, clusters, schema pages and custom pages under `{panel}/{tenant}`. Each model-backed resource must also declare [how the store owns its records](ownership.md).

## Choose the URL key

With the model above, the slug `audio` gives the address `/admin/audio`. To serve it at `/admin/store/audio`, keep the same imports and use this version of `panel()`.

::include[../../../rust/examples/shop/docs/tenancy/src/set_up.rs#tenancy/set-up/3]{meta='title="src/admin/mod.rs"'}

`tenant_slug_attribute(Store::slug)` explicitly selects the column the model already uses. You can choose another column of `Store` for path lookup. `tenant_route_prefix("store")` puts a fixed segment before it. [Domain routing](domains.md) uses the model route key and accepts neither override.

## Choose where members land

The panel root takes the user to their default store. Login follows the same path when there's no intended destination. Use a dashboard or `home_url_with` for the store home.

Users without a store can open an authorized [tenant registration page](tenant-pages.md#register-a-store). Without an available registration page, the panel returns `403` with the `tenancy.waiting` message.

Login, sign-up, verification, second-factor challenges, password confirmation, impersonation and user broadcast channels remain at the panel root. So do application endpoints added with `routes` and `authenticated_routes`. Profile links within a store keep its context.

## Read the selected store

To load the store in application code, import `crate::models::Store` in a helper module. The async `current_store` function reads the typed primary key and calls `Store::find`. It returns `404` if the row has disappeared.

::include[../../../rust/examples/shop/docs/tenancy/src/set_up.rs#tenancy/set-up/4]{meta='title="src/models/store.rs"'}

A handler can also read `request.extension::<Store>()`. Two functions read the store's key once the panel has identified it, in `tenant_middleware`, a handler or a job that the request dispatched:

| Function | Names | Without a store |
|---|---|---|
| `halogen::tenancy::key::<Store>()` | The tenant model, whose key type it returns | An error, as on account routes, and when the tenant isn't a `Store` |
| `halogen::tenancy::key_as::<i64>()` | The key's type alone, for code that doesn't know the tenant model, such as a plugin's | `None`, and when the key doesn't decode as that type |

Both read the same key. Use `key` in the application, where the compiler checks the model, and `key_as` where nothing names `Store`. A job carries the key as JSON, so `key_as` takes the type that it decodes into, here `i64` for the ID.

## Check registration failures

The boot check rejects tenant settings without a tenant model, lookup columns from another model and guest access on a tenant panel.

Test the default redirect, an account without a store, an unknown slug and a store the user can't open.

## See also

- **How-to** [Assign record ownership](ownership.md)
- **How-to** [Switch and manage tenants](tenant-pages.md)
- **Testing** [Test tenant isolation](../testing/tenancy.md)
