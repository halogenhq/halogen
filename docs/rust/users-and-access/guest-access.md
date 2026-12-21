---
title: "Open pages to guests"
description: Show the lists and View pages that a resource's policies allow to visitors who haven't logged in.
type: how-to
related:
  - users-and-access/policies
  - resources/scoping
  - resources/pages
  - concepts/authorization
prerequisites:
  - concepts/authorization
---

Let visitors browse active products without signing in. Give the catalog a public list and a read-only View page. Keep every write behind login and check the [resource policies](policies.md) on direct requests.

## Declare guest-readable policies

Use `Option<&User>` in `CatalogPolicy::view_any` and `view`. The first allows everyone to list products. The second lets admins open any product and limits everyone else to active products.

`CatalogResource::query` applies the same restriction to the list. The resource declares a form for editors, an infolist for View and a table for the list. The final `panel()` registers the resource with `guest_access()` enabled.

::include[../../../rust/examples/shop/docs/users-and-access/src/guest_access.rs#users-and-access/guest-access/1]{meta='title="src/admin/resources/catalog.rs"'}

For a guest, a policy accepting `Option<&User>` runs with `None`. One requiring `&User` denies access without running. That's why the write methods can call `user.is_admin()` directly. Query, filter, search and tab hooks that require a user yield no records for guests.

## Keep public reads limited

Guests get no actions, selection, saved views, widgets or relationship filters. They can visit the lists and View pages their policies allow. Other protected pages, including the dashboard, redirect to login. JSON requests receive a refusal. [Record stores](../../resources/record-stores.md) require a user.

The View page shows a guest the resource's infolist, or else its form, read-only. Each column, entry and field shows when its `visible_for` admits a guest, and a relationship's label shows when the related resource's policy lets a guest list its records. Here the infolist shows the product name, category, USD price and HTML description.

Read the response props as a guest. Every value the browser receives is public, including related values.

## A way in for guests

Guests see **Log in** in the user menu's usual position. It sits at the end of the top bar or, without that bar, at the sidebar's foot.

The link opens the panel login page. If you delegate login, it points to the panel root. Your application handler marked `#[laravel::auth::page(login)]` can then sign the visitor in and return them to the panel.

## Keep tenant panels authenticated

A guest has no tenant membership. Combining the two features fails boot.

```text
it has tenants and guest access, but a guest belongs to no tenant, under which the panel's pages answer: drop `guest_access()`
```

Serve the public catalog from a separate panel without tenants. Require a signed-in member to select a tenant.

## Test public and protected endpoints

Check a protected list first. The test calls `index::<OrderResource>()` without `acting_as` and asserts a redirect to `/admin/login`.

::include[../../../rust/examples/shop/docs/users-and-access/tests/samples/guest_access.rs#users-and-access/guest-access/3]{meta='title="tests/catalog.rs"'}

On a panel with guest access enabled, also request `index::<CatalogResource>()` and assert success. Check that inactive products return `404`, restricted values stay out of the props and writes require login.

## See also

- **Explanation** [Policies and record scopes](../concepts/authorization.md)
- **How-to** [Scope resource records](../resources/scoping.md)
- **Reference** [View page](../../resources/pages.md#view-page)
- **Testing** [Test authorization](../testing/authorization.md)
