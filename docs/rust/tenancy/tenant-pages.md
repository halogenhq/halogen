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

Let members switch stores and give admins separate forms to open a store and edit its name. Configure [the tenant model and membership checks](set-up.md) before adding the pages.

## Switch stores through the menu [#switch-tenants-from-the-tenant-menu]

To add **Storefront** to the tenant menu, import `Icon` and `MenuItem`. The panel registers `Store` and gives the link a store icon. The fixed URL opens in another tab without a tenant segment.

::include[../../../rust/examples/shop/docs/tenancy/src/tenant_pages.rs#tenancy/tenant-pages/1]{meta='title="src/admin/mod.rs"'}

The menu shows the selected store's name, label and logo or initials. Opening it loads the user's stores. With ten or more, users can search the list. Switching stores targets the equivalent page where possible. From a record page it opens the resource list.

Use `MenuItem::action::<A>()` for a [user menu action](../panels/user-menu.md#add-links-and-actions) under the selected tenant. Call `without_tenant_switcher()` to keep menu items but hide other stores. Call `without_tenant_menu()` to hide the whole menu. [Render hooks](../extending/render-hooks.md) can place content around it.

## Register a store

Generate a schema page for store registration.

```shell
laravel make:halogen-page RegisterStore --tenant-registration
```

The generator infers the tenant model. Pass `--model` to choose it explicitly. Shop's `RegisterStorePage` uses `StorePolicy::create` and a `NewStore` input with a name and slug.

::include[../../../rust/examples/shop/src/admin/pages/register_store.rs#tenancy/tenant-pages/3]{meta='title="src/admin/pages/register_store.rs"'}

The form requires both values and limits each to 255 characters. The slug also takes the `alpha_dash` rule. In `submit`, `halogen::tenancy::is_reserved_slug` protects panel paths such as `login`. A separate uniqueness rule checks `Store::slug`.

After creating the store, the handler attaches the user before redirecting to `halogen::tenancy::url(&store)?`. The first request to the store can then pass the membership check.

Registration lives outside the selected tenant at `/admin/new`. An authorized user without a default store can reach it from the panel root.

## Edit the selected store

Generate a profile page for the selected store.

```shell
laravel make:halogen-page EditStoreProfile --tenant-profile
```

`EditStoreProfilePage` checks `StorePolicy::update`. Its `StoreProfile` input contains only the name. Both `mount` and `submit` load the store through the module's async `current()` helper.

::include[../../../rust/examples/shop/src/admin/pages/edit_store_profile.rs#tenancy/tenant-pages/5]{meta='title="src/admin/pages/edit_store_profile.rs"'}

The helper reads the identified key with `halogen::tenancy::key::<Store>()?` and returns `404` if the row is missing. The form never chooses the target store. To edit another attribute, include it in the input, components, mount and update.

## Register both lifecycle pages

Import both page types from `crate::admin::pages`. Register them with `tenant_registration` and `tenant_profile` after `tenant::<Store>()`.

::include[../../../rust/examples/shop/docs/tenancy/src/tenant_pages.rs#tenancy/tenant-pages/6]{meta='title="src/admin/mod.rs"'}

The menu shows links the user's policies allow. Direct requests face the same checks. For the slug `audio`, the store profile opens at `/admin/audio/store`. The user's own profile uses `profile`. Keep the slugs distinct to avoid a boot error.

Shop's store policies reserve both operations for admins. Editing a personal profile grants no right to rename a store.

## See also

- **Explanation** [Tenant boundaries](index.md)
- **How-to** [Build schema pages](../pages/schema-pages.md)
- **How-to** [Require subscriptions](billing.md)
- **Testing** [Test tenant isolation](../testing/tenancy.md)
