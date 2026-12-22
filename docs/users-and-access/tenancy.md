---
title: Tenancy
description: Choose a store for each request, check membership and restrict records to their owners in pages, queries and queued work.
type: how-to
related:
  - users-and-access/tenant-pages
  - users-and-access/authorization
  - test-and-deploy/test-actions
---

Use a tenant-aware panel when the same colleague works in several stores and needs a separate catalog or order book for each.

## Set up a tenant-aware panel [#set-up]

:::rust
Give `Store` a unique slug as its route key and a `users` relation through `store_user`. Implement `Tenant` for the store and `HasTenants<Store>` for the panel user. Return the stores in menu order from `tenants`. Check membership on every request in `can_access_tenant`, including visits from bookmarks.
:::

:::go
Give `models.Store` a unique slug as its route key. Link users through `store_user`. Implement `tenancy.Tenant` on the store and `tenancy.HasTenants[Store]` on the user. Return stores in menu order from `Tenants`. Check membership in `CanAccessTenant` on every visit.
:::

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/set-up-1]{meta='title="src/models/store.rs"'}

::include[../../go/examples/shop/models/store.go#users-and-access/tenancy/set-up-1]{meta='title="models/store.go"'}

:::rust
Register `tenant::<Store>()` on the panel. The model's route key puts Audio at `/admin/audio`. The panel root leads to the first store unless you override `default_tenant`. Use a dashboard or `home_url_with` to select a destination there.
:::

:::go
Register `Tenant[models.Store]()` on the shops panel and add the panel to the application's packages. The model's route key puts Audio at `/shops/audio`. Implement `DefaultTenant` to prefer a particular store. Returning nil falls back to the first store. Use `HomeURLFunc` to choose its landing page.
:::

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/set-up-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/set-up/admin/panel.go#users-and-access/tenancy/set-up-2]{meta='title="admin/panel.go"'}

:::rust
For `/admin/store/audio`, choose the lookup column with `tenant_slug_attribute` and add a single segment with `tenant_route_prefix`. The panel's `routes` and `authenticated_routes` stay outside the tenant path.
:::

:::go
For `/shops/store/audio`, point `TenantSlugAttribute` at the slug field of the store probe and set `TenantRoutePrefix` to `store`.
:::

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/set-up-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/set-up/admin/panel.go#users-and-access/tenancy/set-up-3]{meta='title="admin/panel.go"'}

### Read the selected store

An unknown store and a store the user can't open both return `404`. A user without a store goes to [tenant registration](tenant-pages.md#register-a-store) if allowed. Otherwise the panel returns `403`. Guest access and tenancy together fail boot.

:::rust
`tenant_middleware` runs after membership checks. Handlers can read `request.extension::<Store>()`. Use `tenancy::key::<Store>()` for the primary key or `tenancy::key_as::<i64>()` in code that only knows its type. The latter returns `None` for an absent or incompatible key.
:::

:::go
`TenantMiddleware` runs after membership checks. Read the primary key with `tenancy.Key[int64](ctx)`. Check the boolean before loading the store. It is false if the key is absent or can't decode into that type.
:::

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/set-up-4]{meta='title="src/models/store.rs"'}

::include[../../go/examples/shop/models/current_store.go#users-and-access/tenancy/set-up-4]{meta='title="models/current_store.go"'}

## Ownership

Every model resource must declare ownership or explicitly share its records. A record from another store falls outside the [resource scope](authorization.md#scoping), including on writes.

### Own records through a tenant key

Set :rust[`tenant = Store` and `tenant_ownership_relationship = Coupon::store_id`]:go[`TenantOwnershipRelationship` with a pointer to `StoreID`]. Halogen fills the key on creation. Boot rejects a form field, editable or searchable column or filter that uses it.

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/ownership-2]{meta='title="src/admin/resources/coupons.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/ownership/coupons/coupons.go#users-and-access/tenancy/ownership-2]{meta='title="admin/coupons.go"'}

For indirect ownership, name the belongs-to relation to the parent. Register the parent's tenant-owned resource in the panel.

### Share records

:::warning
:rust[`without_tenant_scope`]:go[`WithoutTenantScope`] exposes the same records to all stores, subject to the resource's own scope and policy.
:::

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/ownership-3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/ownership/categories/categories.go#users-and-access/tenancy/ownership-3]{meta='title="admin/categories.go"'}

To share a supplier with selected stores, point ownership at its belongs-to-many relation to stores. Use a join table with the two keys. Creation links the current store. If a custom :rust[`create_record`]:go[`CreateRecordFunc`] already made the link, Halogen skips it.

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/ownership-4]{meta='title="src/admin/resources/suppliers.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/ownership/suppliers/suppliers.go#users-and-access/tenancy/ownership-4]{meta='title="admin/suppliers.go"'}

### Check uniqueness within a store

:rust[`unique()`]:go[`Unique()`] checks the selected store for direct and join-table ownership, in a relation manager's form too. Match the database constraint to the rule, such as a unique index on `store_id` and `code`. With parent ownership, automatic uniqueness fails boot. Use :rust[an explicit `Rule::unique` with the intended conditions]:go[`UniqueWhere`] or a direct key.

### Work outside a request

Queued actions, imports and exports carry the dispatching tenant. Direct model queries have no automatic scope. Filter them by tenant key or use the [resource's scoped query](authorization.md#reuse-the-scope-in-your-own-code).

:::rust
In commands, iterate stores and filter each query. In tests, establish the context with `.tenant(&store).scope(async || ..)`.
:::

:::go
For a command or scheduled task, call the panel's `InTenant(ctx, &store)` for each store. Pass the returned context to queries and URL helpers.
:::
