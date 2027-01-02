---
title: Tenancy
description: Keep the records of each store, team or company apart in one panel, and let users switch between them.
---

## Introduction

One panel may serve several groups that must not see each other's records. Our shop may have several stores, for example, each with its own team and its own coupons. In Halogen, each of these groups is a tenant.

You tell the panel which model is the tenant using the :rust[`tenant`]:go[`Tenant`]:php[`tenant`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/set-up-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/set-up/admin/panel.go#users-and-access/tenancy/set-up-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/AdminPanelProvider.php#users-and-access/tenancy/set-up-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

Every page then belongs to one store, and has the store in its address, such as :rust[`/admin/audio/orders`]:go[`/shops/audio/orders`]:php[`/admin/audio/orders`]. A menu lets the user switch to another store.

All stores share one database. Halogen tells their records apart by the [store that owns each one](#ownership), and doesn't give a store a database of its own.

:::rust
If each store needs a database of its own, run your application once for each of them, with its own `DATABASE_URL`. Don't switch the connection on each request, since exports, imports and queued actions run outside it.
:::

:::go
If each store needs a database of its own, run your application once for each of them, with its own `DATABASE_URL`. Don't switch the connection on each request, since exports, imports and queued actions run outside it.
:::

## Setting up the models [#set-up]

:rust[Implement `Tenant` on the store, which gives it a name and a logo. Then implement `HasTenants` on the user, which says which stores they may open.]:go[Give the store a name and a logo with two methods. Then add two methods to the user, which say which stores they may open.]:php[Implement `Tenant` on the store, which gives it a name, and `HasTenantAvatar`, which gives it a logo. Then implement `HasTenants` on the user, which says which stores they may open.] This example keeps the members of each store in a `store_user` table:

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/set-up-1]{meta='title="src/models/store.rs"'}

::include[../../go/examples/shop/models/store.go#users-and-access/tenancy/set-up-1]{meta='title="models/store.go"'}

::include[../../php/examples/shop/docs/models/Store.php#users-and-access/tenancy/set-up-1]{meta='title="app/Models/Store.php"'}

::include[../../php/examples/shop/docs/app/Tenancy/User.php#users-and-access/tenancy/set-up-1]{meta='title="app/Models/User.php"'}

- :rust[`name`]:go[`TenantName`]:php[`tenantName`] and :rust[`avatar_url`]:go[`TenantAvatarURL`]:php[`tenantAvatarUrl`] are what the menu shows. The logo is optional.
- :rust[`tenants`]:go[`Tenants`]:php[`panelTenants`] lists the user's stores, in the order of the menu.
- :rust[`can_access_tenant`]:go[`CanAccessTenant`]:php[`canAccessTenant`] says whether the user may open one store. Halogen asks on every request, so a bookmark stops working once a user leaves the store.

In this example, an admin may open every store without being a member.

The store's address comes from the model's route key, which is its slug here. Give the slug a unique index.

### Choosing the first store

After login, the panel opens the first store of the list. :rust[You may open another one with a `default_tenant` method on the user, beside the ones above.]:go[You may open another one with a `DefaultTenant` method on the user, beside the ones above.]:php[To open another one, implement `HasDefaultTenant` on the user too.] This example opens the oldest store:

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/default-tenant]{meta='title="src/models/store.rs"'}

::include[../../go/examples/shop/models/store.go#users-and-access/tenancy/default-tenant]{meta='title="models/store.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/Choosing/User.php#users-and-access/tenancy/default-tenant]{meta='title="app/Models/User.php"'}

:go[If you return `nil`, the panel opens the first store of the list.]:php[If you return `null`, the panel opens the first store of the list.]

A user without any store goes to the page that [opens a store](tenant-domains-and-billing.md#register-a-store), if your panel has it and they may use it. Otherwise they get a `403`.

### Choosing the first page

Inside a store, the user first sees the [dashboard](../widgets/dashboards.md). To send them to another page, such as the orders of that store, pass a function to the panel's :rust[`home_url_with`]:go[`HomeURLFunc`]:php[`homeUrlUsing`] method. [Panels](../panels/index.md) shows an example.

### Changing the address

If your model's route key is its ID, the address shows the ID. :rust[You may choose another column using `tenant_slug_attribute`, such as the slug.]:go[You may choose another column using `TenantSlugAttribute`, such as the slug.]:php[You may choose another column, such as the slug, with the second argument of `tenant`.]

To put a word in front of the store, use :rust[`tenant_route_prefix`]:go[`TenantRoutePrefix`]:php[`tenantRoutePrefix`]. With this example, the address becomes :rust[`/admin/store/audio`]:go[`/shops/store/audio`]:php[`/admin/store/audio`]:

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/set-up-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/set-up/admin/prefix.go#users-and-access/tenancy/set-up-3]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/Snippets.php#users-and-access/tenancy/set-up-3]{meta='title="app/Providers/AdminPanelProvider.php"'}

The prefix is a single word of letters, digits, dashes and underscores.

The login page, the page that [opens a store](tenant-domains-and-billing.md#register-a-store) and the [routes you add yourself](../panels/index.md) stay outside the store's address. The user's [profile](profile.md) is inside it, like the other pages.

You may also give each store [its own domain](tenant-domains-and-billing.md#domains).

## Reading the current store

Your own code often needs the store that the user is working in. :rust[You may load it from its key:]:go[You may load it from its key:]:php[The `CurrentTenant` class holds it:]

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/set-up-4]{meta='title="src/models/store.rs"'}

::include[../../go/examples/shop/models/current_store.go#users-and-access/tenancy/set-up-4]{meta='title="models/current_store.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/StoreReport.php#users-and-access/tenancy/set-up-4]{meta='title="app/Reports/StoreReport.php"'}

:::rust
`tenancy::key` fails outside a store's page. If your code may also run elsewhere, use `tenancy::key_as::<i64>()`, which returns `None` there, or if the key has another type. In a handler, `request.extension::<Store>()` gives you the loaded store.
:::

:::go
`tenancy.Key` returns `false` outside a store's page, or if the key has another type. Check it before you load the store.
:::

:::php
The `get` method returns the current store, or `null` outside a store's page. The `url` method of the same class returns the address of a store in the panel.
:::

:::rust
To get the address of a store in the panel, use `tenancy::url`. If you only need a text that identifies the store, such as in a log, use `tenancy::id()`.

If you write a [plugin](../plugins/build-a-plugin.md), you may not know whether the panel has tenants. Ask its `has_tenancy()`, and get the type of the model from `tenant_model()`.
:::

:::go
To get the address of a store in the panel, use `tenancy.URL`. If you only need a text that identifies the store, such as in a log, use `tenancy.ID`.

If you write a [plugin](../plugins/build-a-plugin.md), you may not know whether the panel has tenants. Ask its `Info()`, which has a `HasTenancy` method and a `TenantModel` field with the type of the model.
:::

A store that doesn't exist and a store that the user may not open both answer with a `404`.

### Running code on each request

You may run a middleware once the store is known, using the :rust[`tenant_middleware`]:go[`TenantMiddleware`]:php[`tenantMiddleware`] method. This one adds the store to every line of the log:

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/tenant-middleware]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/set-up/admin/log_store.go#users-and-access/tenancy/tenant-middleware]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/LogStore.php#users-and-access/tenancy/tenant-middleware]{meta='title="app/Http/Middleware/LogStore.php"'}

::include[../../php/examples/shop/docs/app/Tenancy/Snippets.php#users-and-access/tenancy/tenant-middleware]{meta='title="app/Providers/AdminPanelProvider.php"'}

It runs after Halogen has checked that the user may open the store. The [HTTP API](../ai-and-api/http-api.md) and the [MCP server](../ai-and-api/mcp-server.md) don't run it, so don't use it to decide who may do what.

## Saying who owns the records [#ownership]

Each resource with a model must say how its records belong to a store. :rust[If one doesn't, the panel fails to boot, so you can't forget it.]:go[If one doesn't, the panel fails to boot, so you can't forget it.]:php[If one doesn't, its pages fail and so does the panel's test, so you can't forget it.]

A user never reaches a record of another store. This is true for lists, searches, selects and saves. Your [own queries](#working-outside-a-request) are the exception. A list of records that the stores share shows, counts and totals the related records of the current store alone.

### By a column

The simplest way is a column with the store's key, such as `store_id`. :rust[Pass it to the resource as its `tenant_ownership_relationship`:]:go[Pass it to the resource as its `TenantOwnershipRelationship`:]:php[Return its relation from the resource's `tenantOwnershipRelationship` method:]

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/ownership-2]{meta='title="src/admin/resources/coupons.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/ownership/coupons/coupons.go#users-and-access/tenancy/ownership-2]{meta='title="admin/coupons.go"'}

::include[../../php/examples/shop/docs/admin/CouponResource.php#users-and-access/tenancy/ownership-2]{meta='title="app/Admin/CouponResource.php"'}

Halogen fills the column when a user creates a coupon. :rust[The user can't choose it, so the panel fails to boot if a form field, a filter, or a searchable or editable column uses it.]:go[The user can't choose it, so the panel fails to boot if a form field, a filter, or a searchable or editable column uses it.]:php[The user can't choose it, so the panel's test fails if a form field writes it.]

### Through a parent

Some records have no column of their own. When a customer uses a coupon, that use belongs to the coupon, and the coupon belongs to the store. :rust[In this case, pass the relationship to the parent:]:go[In this case, pass the relationship to the parent:]:php[In this case, return the relation to the parent:]

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/ownership-parent]{meta='title="src/admin/resources/redemptions.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/ownership/redemptions/redemptions.go#users-and-access/tenancy/ownership-parent]{meta='title="admin/redemptions.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/RedemptionResource.php#users-and-access/tenancy/ownership-parent]{meta='title="app/Admin/RedemptionResource.php"'}

The parent needs a resource in the same panel, which says who owns it.

### By several stores

A supplier may deliver to two of your stores, but not to the third. :rust[If a join table links the records to the stores, pass that relationship:]:go[If a join table links the records to the stores, pass that relationship:]:php[If a pivot table links the records to the stores, return that relation:]

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/ownership-4]{meta='title="src/admin/resources/suppliers.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/ownership/suppliers/suppliers.go#users-and-access/tenancy/ownership-4]{meta='title="admin/suppliers.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/SupplierResource.php#users-and-access/tenancy/ownership-4]{meta='title="app/Admin/SupplierResource.php"'}

Halogen links a supplier that a user creates to the current store. :rust[If your own `create_record` already linked it, Halogen doesn't do it again.]:go[If your own `CreateRecordFunc` already linked it, Halogen doesn't do it again.]:php[If a hook already linked it, Halogen doesn't do it again.]

### By every store

If all stores share the same records, such as the categories, :rust[say so using `without_tenant_scope`:]:go[say so using `WithoutTenantScope`:]:php[return `false` from `isScopedToTenant`:]

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/ownership-3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/ownership/categories/categories.go#users-and-access/tenancy/ownership-3]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/CategoryResource.php#users-and-access/tenancy/ownership-3]{meta='title="app/Admin/CategoryResource.php"'}

:::warning
Every store then sees and changes the same records. The resource's policy and query still apply.
:::

### From another service

A resource that [reads from another service](../resources/custom-data-sources.md) has no query for Halogen to limit. Read the current store's key in your code, and only return its records.

## Checking unique values

Two stores may both have a coupon named `WELCOME10`. The :rust[`unique`]:go[`Unique`]:php[`unique`] rule of a field only looks at the current store, also in the form of a [relation manager](../resources/managing-relationships.md). Match it in your database, with a unique index on `store_id` and `code` together.

The rule also works for records that belong to several stores:php[, or to a store through a parent]. It then looks at the records of the current store.

:::rust
It doesn't work for records that belong to a store through a parent, and the panel fails to boot. Write a `Rule::unique` with your own conditions, or add a column for the store.
:::

:::go
It doesn't work for records that belong to a store through a parent, and the panel fails to boot. Use `UniqueWhere` with your own conditions, or add a column for the store.
:::

## Working outside a request

A queued action, an import or an export remembers the store it was started from. So does a job that your own code dispatches from a page.

:rust[A command or a scheduled task has no store. Enter each store using the panel's `in_tenant` method:]:go[A command or a scheduled task has no store. Enter each store using the panel's `InTenant` method, and pass on the context that it returns:]:php[A command or a scheduled task has no store. Enter each store using the `run` method of `CurrentTenant`. It takes the panel's ID, the store and your code:]

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/outside-a-request]{meta='title="src/console/coupon_counts.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/ownership/coupons/counts.go#users-and-access/tenancy/outside-a-request]{meta='title="admin/coupon_counts.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/CouponCounts.php#users-and-access/tenancy/outside-a-request]{meta='title="app/Console/Commands/CouponCounts.php"'}

:::warning
A query on your model isn't limited to the current store, also inside the panel. Start from the resource's [scoped query](authorization.md#reuse-the-scope-in-your-own-code) instead.
:::

:::rust
`halogen::panel` returns the first panel of these users. If the stores belong to another one, get it by its ID, as in `laravel::resolve::<Panel<User, Warehouse>>().await?`.

Enter one store after the other. `in_tenant` fails if your code is in a store already, also in one that you entered at the same time. Wait for each task that you spawn inside it, because the task shares the store.

In a test, you may enter a store with `.tenant(&store).scope(async || ..)`.
:::

[Testing Actions & Accounts](../testing/actions-and-accounts.md) shows how to check that one store can't reach the records of another.

A panel with tenants can't be [open to guests](authorization.md#guest-access), as a guest belongs to no store.

## Available methods

These belong to the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Tenant | `tenant` | `Tenant` | `tenant` | Choose the model that the panel is split by. |
| Address | `tenant_slug_attribute`, `tenant_route_prefix` | `TenantSlugAttribute`, `TenantRoutePrefix` | `tenant`, `tenantRoutePrefix` | Choose the column and the word in the address. |
| Ask | `has_tenancy`, `tenant_model` | `Info` |  | Tell whether a panel has tenants, and of which model. |
| Middleware | `tenant_middleware` | `TenantMiddleware` | `tenantMiddleware` | Run code once the tenant is known. |
| Outside a request | `in_tenant` | `InTenant` | `CurrentTenant::run` | Enter a tenant from a command. |

These belong to your models:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Name and logo | `name`, `avatar_url` | `TenantName`, `TenantAvatarURL` | `tenantName`, `tenantAvatarUrl` | Show the tenant in the menu. |
| Membership | `tenants`, `can_access_tenant` | `Tenants`, `CanAccessTenant` | `panelTenants`, `canAccessTenant` | List a user's tenants, and check one. |
| First tenant | `default_tenant` | `DefaultTenant` | `defaultTenant` | Choose the tenant that opens after login. |

These belong to a resource:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Owner | `tenant_ownership_relationship` | `TenantOwnershipRelationship` | `tenantOwnershipRelationship` | Say how a record belongs to a tenant. |
| Shared | `without_tenant_scope` | `WithoutTenantScope` | `isScopedToTenant` | Share the records between all tenants. |

And these you may call in your own code:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Key | `tenancy::key`, `tenancy::key_as` | `tenancy.Key` | `CurrentTenant::get` | Read the current tenant's key. |
| Identity | `tenancy::id` | `tenancy.ID` |  | Read a text that identifies the tenant. |
| Address | `tenancy::url` | `tenancy.URL` | `CurrentTenant::url` | Get a tenant's address in the panel. |
