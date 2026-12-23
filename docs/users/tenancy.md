---
title: Tenancy
description: Keep the records of each store, team or company apart in one panel, and let users switch between them.
type: how-to
related:
  - users/tenant-domains-and-billing
  - users/authorization
  - panels/index
  - testing/actions-and-accounts
---

## Introduction

Sometimes the same panel serves several groups that must not see each other's records. Our shop may have several stores, for example, each with its own team and its own coupons. In Halogen, each of these groups is a tenant.

You tell the panel which model is the tenant using the :rust[`tenant`]:go[`Tenant`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/set-up-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/set-up/admin/panel.go#users-and-access/tenancy/set-up-2]{meta='title="admin/panel.go"'}

Every page then belongs to one store, and has the store in its address, such as :rust[`/admin/audio/orders`]:go[`/shops/audio/orders`]. A menu lets the user switch to another store.

## Setting up the models [#set-up]

:rust[Implement `Tenant` on the store, which gives it a name and a logo. Then implement `HasTenants` on the user, which says which stores they may open.]:go[Give the store a name and a logo with two methods. Then add two methods to the user, which say which stores they may open.] This example keeps the members of each store in a `store_user` table:

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/set-up-1]{meta='title="src/models/store.rs"'}

::include[../../go/examples/shop/models/store.go#users-and-access/tenancy/set-up-1]{meta='title="models/store.go"'}

- :rust[`name` and `avatar_url`]:go[`TenantName` and `TenantAvatarURL`] are what the menu shows. The logo is optional.
- :rust[`tenants`]:go[`Tenants`] lists the user's stores, in the order of the menu.
- :rust[`can_access_tenant`]:go[`CanAccessTenant`] says whether the user may open one store. Halogen asks on every request, so a bookmark stops working once a user leaves the store.

An admin may open every store here, without being a member.

The store's address comes from the model's route key, which is its slug here. Give the slug a unique index.

### Choosing the first store

After login, the panel opens the first store of the list. You may open another one with a :rust[`default_tenant`]:go[`DefaultTenant`] method on the user, beside the ones above. This example opens the oldest store:

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/default-tenant]{meta='title="src/models/store.rs"'}

::include[../../go/examples/shop/models/store.go#users-and-access/tenancy/default-tenant]{meta='title="models/store.go"'}

:go[If you return `nil`, the panel opens the first store of the list.]

A user without any store goes to the page that [opens a new one](tenant-domains-and-billing.md#register-a-store), if your panel has it and they may use it. Otherwise they get a `403`.

### Choosing the first page

Inside a store, the user first sees the [dashboard](../widgets/dashboards.md). To send them to another page, such as the orders of that store, pass a function to the panel's :rust[`home_url_with`]:go[`HomeURLFunc`] method. The [panels page](../panels/index.md) shows an example.

### Changing the address

If your model's route key is its ID, the address shows the ID. You may choose another column using :rust[`tenant_slug_attribute`]:go[`TenantSlugAttribute`], such as the slug. To put a word in front of it, use :rust[`tenant_route_prefix`]:go[`TenantRoutePrefix`]. With this example, the address becomes :rust[`/admin/store/audio`]:go[`/shops/store/audio`]:

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/set-up-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/set-up/admin/prefix.go#users-and-access/tenancy/set-up-3]{meta='title="admin/panel.go"'}

The prefix is a single word of letters, digits, dashes and underscores. The login page, the page that [opens a store](tenant-domains-and-billing.md#register-a-store) and the [routes you add yourself](../panels/index.md) stay outside the store's address. The user's [profile](profile.md) is inside it, like the other pages.

You may also give each store [its own domain](tenant-domains-and-billing.md#domains).

## Reading the current store

Your own code often needs the store that the user is working in. You may load it from its key:

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/set-up-4]{meta='title="src/models/store.rs"'}

::include[../../go/examples/shop/models/current_store.go#users-and-access/tenancy/set-up-4]{meta='title="models/current_store.go"'}

:::rust
`tenancy::key` fails outside a store's page. If your code may also run elsewhere, use `tenancy::key_as::<i64>()`, which returns `None` there, or if the key has another type. In a handler, `request.extension::<Store>()` gives you the loaded store.
:::

:::go
`tenancy.Key` returns `false` outside a store's page, or if the key has another type. Check it before you load the store.
:::

If you only need a text that identifies the store, such as in a log, use :rust[`tenancy::id()`]:go[`tenancy.ID`]. For the address of a store in the panel, use :rust[`tenancy::url`]:go[`tenancy.URL`].

If you write a [plugin](../plugins/build-a-plugin.md), you may not know whether the panel has tenants. Ask its :rust[`has_tenancy()`, and get the type of the model from `tenant_model()`]:go[`Info()`, which has a `HasTenancy` method and a `TenantModel` field with the type of the model].

A store that doesn't exist and a store that the user may not open both answer with a `404`.

### Running code on each request

You may run a middleware once the store is known, using the :rust[`tenant_middleware`]:go[`TenantMiddleware`] method. This one adds the store to every line of the log:

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/tenant-middleware]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/set-up/admin/log_store.go#users-and-access/tenancy/tenant-middleware]{meta='title="admin/panel.go"'}

It runs after Halogen has checked that the user may open the store.

## Saying who owns the records [#ownership]

Each resource with a model must say how its records belong to a store. If one doesn't, the panel fails to boot, so you can't forget it.

A user never reaches a record of another store. This is true for lists, searches, selects and saves. Your [own queries](#working-outside-a-request) are the exception. The numbers a list works out from related records, such as [a count](../tables/relationship-columns.md#counting-related-records), are another: they include the related records of every store.

### By a column

The simplest way is a column with the store's key, such as `store_id`. Pass it to the resource as its :rust[`tenant_ownership_relationship`]:go[`TenantOwnershipRelationship`]:

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/ownership-2]{meta='title="src/admin/resources/coupons.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/ownership/coupons/coupons.go#users-and-access/tenancy/ownership-2]{meta='title="admin/coupons.go"'}

Halogen fills the column as a coupon is created. The user can't choose it, so the panel fails to boot if a form field, a filter, or a searchable or editable column uses it.

### Through a parent

Some records have no column of their own. When a customer uses a coupon, that use belongs to the coupon, and the coupon belongs to the store. In this case, pass the relationship to the parent:

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/ownership-parent]{meta='title="src/admin/resources/redemptions.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/ownership/redemptions/redemptions.go#users-and-access/tenancy/ownership-parent]{meta='title="admin/redemptions.go"'}

The parent needs a resource in the same panel, which says who owns it.

### By several stores

A supplier may deliver to two of your stores, but not to the third. If the records and the stores are linked through a join table, pass that relationship:

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/ownership-4]{meta='title="src/admin/resources/suppliers.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/ownership/suppliers/suppliers.go#users-and-access/tenancy/ownership-4]{meta='title="admin/suppliers.go"'}

A supplier that you create is linked to the current store. If your own :rust[`create_record`]:go[`CreateRecordFunc`] already linked it, Halogen doesn't do it again.

### By every store

If all stores share the same records, such as the categories, say so using :rust[`without_tenant_scope`]:go[`WithoutTenantScope`]:

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/ownership-3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/ownership/categories/categories.go#users-and-access/tenancy/ownership-3]{meta='title="admin/categories.go"'}

:::warning
Every store then sees and changes the same records. The resource's policy and query still apply.
:::

### From another service

A resource that [reads from another service](../resources/custom-data-sources.md) has no query for Halogen to limit. Read the current store's key in your code, and only return its records.

## Checking unique values

Two stores may both have a coupon named `WELCOME10`. The :rust[`unique`]:go[`Unique`] rule of a field knows this, and only looks at the current store, also in the form of a [relation manager](../resources/managing-relationships.md). Match it in your database, with a unique index on `store_id` and `code` together.

The rule also works for records that belong to several stores. It then looks at the records of the current store.

It doesn't work for records that belong to a store through a parent, and the panel fails to boot. :rust[Write a `Rule::unique` with your own conditions]:go[Use `UniqueWhere` with your own conditions], or add a column for the store.

## Working outside a request

A queued action, an import or an export remembers the store it was started from. You don't have to do anything.

A command or a scheduled task has no store. :rust[A query on your model returns the records of every store, so filter it yourself:]:go[Enter each store using the panel's `InTenant` method, and pass on the context that it returns:]

::include[../../rust/examples/shop/docs/users-and-access/src/tenancy.rs#users-and-access/tenancy/outside-a-request]{meta='title="src/console/coupon_counts.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenancy/ownership/coupons/counts.go#users-and-access/tenancy/outside-a-request]{meta='title="admin/coupon_counts.go"'}

The same is true inside the panel: a query on your model isn't limited to the current store. Start from the resource's [scoped query](authorization.md#reuse-the-scope-in-your-own-code) instead.

:::rust
In a test, you may enter a store with `.tenant(&store).scope(async || ..)`.
:::

The [testing page](../testing/actions-and-accounts.md) shows how to check that one store can't reach the records of another.

A panel with tenants can't be [open to guests](authorization.md#guest-access), as a guest belongs to no store.

## Available methods

These belong to the panel:

| Option | Rust | Go | Does |
|---|---|---|---|
| Tenant | `tenant` | `Tenant` | Choose the model that the panel is split by. |
| Address | `tenant_slug_attribute`, `tenant_route_prefix` | `TenantSlugAttribute`, `TenantRoutePrefix` | Choose the column and the word in the address. |
| Ask | `has_tenancy`, `tenant_model` | `Info` | Tell whether a panel has tenants, and of which model. |
| Middleware | `tenant_middleware` | `TenantMiddleware` | Run code once the tenant is known. |
| Outside a request | | `InTenant` | Enter a tenant from a command. |

These belong to your models:

| Option | Rust | Go | Does |
|---|---|---|---|
| Name and logo | `name`, `avatar_url` | `TenantName`, `TenantAvatarURL` | Show the tenant in the menu. |
| Membership | `tenants`, `can_access_tenant` | `Tenants`, `CanAccessTenant` | List a user's tenants, and check one. |
| First tenant | `default_tenant` | `DefaultTenant` | Choose the tenant that opens after login. |

These belong to a resource:

| Option | Rust | Go | Does |
|---|---|---|---|
| Owner | `tenant_ownership_relationship` | `TenantOwnershipRelationship` | Say how a record belongs to a tenant. |
| Shared | `without_tenant_scope` | `WithoutTenantScope` | Share the records between all tenants. |

And these you may call in your own code:

| Option | Rust | Go | Does |
|---|---|---|---|
| Key | `tenancy::key`, `tenancy::key_as` | `tenancy.Key` | Read the current tenant's key. |
| Identity | `tenancy::id` | `tenancy.ID` | Read a text that identifies the tenant. |
| Address | `tenancy::url` | `tenancy.URL` | Get a tenant's address in the panel. |
