---
title: "Switch, register and manage tenants"
description: Let members switch stores, register a tenant and edit its profile through authorized schema pages.
type: how-to
related:
  - tenancy
  - pages/schema-pages
  - panels/user-menu
  - extending/render-hooks
  - testing/tenancy
prerequisites:
  - tenancy
filament: Tenancy
---

Put store selection and store management in the tenant menu. Complete [tenant setup](set-up.md) before registering the lifecycle pages.

## Switch stores through the menu [#switch-tenants-from-the-tenant-menu]

Add application links and commands with `TenantMenuItems`:

::include[../../../go/examples/shop/docs/tenancy/tenant-pages/menu/panel.go#tenancy/tenant-pages/1]{meta='title="admin/panel.go"'}

The menu displays the current store's name, from its `TenantName`, and its image, from its `TenantAvatarURL`, or its initials. Opening it loads the user's other stores. From an ordinary page, switching targets the equivalent page; from a record page, it leads to the resource list. At ten tenants, a search field narrows the choices.

`TenantMenuItems` takes links, `navigation.NewMenuItem`, and actions, `navigation.NewActionMenuItem`, which run for the user under the current tenant. Literal URLs don't gain a tenant segment. `WithoutTenantSwitcher` removes the other tenants but keeps the menu's items; `WithoutTenantMenu` removes the whole menu. [Render hooks](../extending/render-hooks.md) can surround its location, at `schema.RenderHookTenantMenuBefore` and `RenderHookTenantMenuAfter`.

## Register a store

Generate the schema page:

```shell
laravel make:halogen-page RegisterStore --tenant-registration
```

The generator reads the panel's tenant model; `--model` names it. The page's submit owns store creation and first membership:

::include[../../../go/examples/shop/docs/tenancy/tenant-pages/admin/register_store.go#tenancy/tenant-pages/3]{meta='title="admin/register_store.go"'}

Register it with `TenantRegistration(RegisterStorePage())`. Its `/shops/new` route sits outside any tenant. A user with no store lands there when the page's ability allows them.

Check reserved and duplicate slugs before creation. `tenancy.IsReservedSlug` names the panel-root segments that a store's slug would shadow, such as `new` or `logout`. Create the membership before the redirect to `tenancy.URL`, so the resulting tenant request passes the same membership check as every other request.

## Edit the selected store

```shell
laravel make:halogen-page EditStoreProfile --tenant-profile
```

The profile mounts and submits the current tenant, which the request's URL names and `tenancy.Key` reads, as Shop's `models.CurrentStore` does:

::include[../../../go/examples/shop/docs/tenancy/tenant-pages/admin/edit_store_profile.go#tenancy/tenant-pages/5]{meta='title="admin/edit_store_profile.go"'}

The page's slug gives `/shops/audio/store`. Its ability controls both the menu link and direct access. Add columns to the data type, the form, the mount and the update together; don't accept an ownership target from arbitrary form input.

## Register both lifecycle pages

::include[../../../go/examples/shop/docs/tenancy/tenant-pages/admin/panel.go#tenancy/tenant-pages/6]{meta='title="admin/panel.go"'}

These registrations place links in the tenant menu instead of the sidebar, for the users whom each page's ability allows. The store profile stays open to a store that hasn't subscribed. Keep the store profile's slug distinct from the user profile's `profile` slug; duplicate page paths fail boot.

User account details and store details remain different workflows. A member authorized to edit their own name doesn't thereby gain permission to change the store.

## See also

- Explanation: [Tenant boundaries](index.md)
- How-to: [Require a tenant subscription](billing.md)
- How-to: [Customize the user menu](../panels/user-menu.md)
- How-to: [Assign tenant ownership to records](ownership.md)
