---
title: "Switch, register and manage tenants"
description: Let members switch stores, register a tenant and edit its profile through authorized schema pages.
type: how-to
related:
  - tenancy
  - panels/pages
  - panels/navigation
  - extending/render-hooks
  - testing/tenancy
prerequisites:
  - tenancy
filament: Tenancy
---

Let members switch stores, and give admins separate forms to open a store and edit its name. Complete [the tenant setup](set-up.md) before you add the pages.

## Switch stores through the menu [#switch-tenants-from-the-tenant-menu]

Add links and commands to the tenant menu with `TenantMenuItems`:

::include[../../../go/examples/shop/docs/tenancy/tenant-pages/menu/panel.go#tenancy/tenant-pages/1]{meta='title="admin/panel.go"'}

The menu shows the selected store's name, from its `TenantName`, and its image, from its `TenantAvatarURL`, or its initials. Opening it loads the user's other stores, and with ten or more a search field narrows them. Switching stores targets the equivalent page, and from a record page it opens the resource's list.

`TenantMenuItems` takes links, `navigation.NewMenuItem`, and actions, `navigation.NewActionMenuItem`, which run for the user under the selected tenant as [a user menu's actions](../../panels/navigation.md#user-menu) do. A literal URL gains no tenant segment. `WithoutTenantSwitcher` hides the other stores and keeps the menu's items, and `WithoutTenantMenu` hides the whole menu. [Render hooks](../extending/render-hooks.md) place content around it, at `schema.RenderHookTenantMenuBefore` and `RenderHookTenantMenuAfter`.

## Register a store

Generate a [schema page](../../panels/pages.md#schema-pages) for store registration:

```shell
laravel make:halogen-page RegisterStore --tenant-registration
```

The generator reads the panel's tenant model, and `--model` names another. The page's submit creates the store and its first membership:

::include[../../../go/examples/shop/docs/tenancy/tenant-pages/admin/register_store.go#tenancy/tenant-pages/3]{meta='title="admin/register_store.go"'}

Check reserved and duplicate slugs before creation. `tenancy.IsReservedSlug` names the segments under the panel's root that a store's slug would shadow, such as `new` or `logout`. Attach the user before the redirect to `tenancy.URL`, so the first request to the store passes the same membership check as every other request.

Registration answers at `/shops/new`, outside any tenant. A user with no store lands there when the page's ability lets them.

## Edit the selected store

Generate a profile page for the selected store:

```shell
laravel make:halogen-page EditStoreProfile --tenant-profile
```

The profile mounts and submits the selected tenant, which the request's URL names and `tenancy.Key` reads, as Shop's `models.CurrentStore` does:

::include[../../../go/examples/shop/docs/tenancy/tenant-pages/admin/edit_store_profile.go#tenancy/tenant-pages/5]{meta='title="admin/edit_store_profile.go"'}

The form never chooses the target store. To edit another attribute, add it to the data type, the form, the mount and the update together.

## Register both lifecycle pages

Register the pages with `TenantRegistration` and `TenantProfile` after `Tenant[models.Store]()`:

::include[../../../go/examples/shop/docs/tenancy/tenant-pages/admin/panel.go#tenancy/tenant-pages/6]{meta='title="admin/panel.go"'}

The tenant menu shows each page's link to the users whom its ability lets in, and direct requests meet the same check. For the store `audio`, the profile opens at `/shops/audio/store`, and it stays open to a store that hasn't subscribed. The user's own profile takes the slug `profile`. Keep the two slugs apart, since duplicate page paths fail the boot.

A member's account details and the store's details stay separate workflows. A member who may edit their own name gains no right to rename the store.

## See also

- Explanation: [Tenant boundaries](index.md)
- How-to: [Build schema pages](../../panels/pages.md#schema-pages)
- How-to: [Require a tenant subscription](billing.md)
- Testing: [Test tenant isolation](../testing/tenancy.md)
