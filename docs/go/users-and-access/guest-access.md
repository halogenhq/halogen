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

Publish a read-only catalog through a resource's policies, and keep every write behind a login. A guest opens the lists and View pages that the policies allow them, and finds a **Log in** link where the user menu sits. Start from the resource's [policy methods](policies.md).

## Declare guest-readable policies

Add `GuestAccess` to the panel, and give the resource's policy a `GuestViewAny` and a `GuestView`, Laravel Go's `auth.GuestAbility`, which a guest may pass:

::include[../../../go/examples/shop/docs/users-and-access/guest-access/admin/catalog.go#users-and-access/guest-access/1]{meta='title="admin/catalog.go"'}

An `auth.Ability`, such as the policy's `Create`, denies a guest without running. An `auth.GuestAbility` runs with a nil user, so decide there which records a guest reads. The resource's `QueryFunc` receives the same nil user. Keep the catalog to its active products in the query as well as in the policy, since a record outside the query is a `404`.

A resource over a [record store](../../resources/record-stores.md) opens to guests the same way. Its store's methods receive the nil user, so return only public records for one.

## Keep public reads limited

A guest opens the lists and View pages that the policies allow, with no action, selection, saved view, widget or relationship filter, whose choices would be records. Any other page, the dashboard included, sends them to log in, and a request that asks for JSON is refused instead. A record that the policy's `GuestView` denies sends a guest to log in too.

The View page shows a guest the resource's infolist, or else its form, read-only. Each field and entry shows when its `VisibleFor` admits a guest. Read the page's props as a guest: a value that the browser receives is public, whatever the page draws.

## A way in for guests

Where the user menu sits for a user, a guest finds a **Log in** link: at the end of the bar above the page, or at the sidebar's foot in a panel without that bar. The link goes to the panel's own login page, or, for a panel with `WithoutLogin`, to the application's route named `login`, which takes the guest and returns them with `auth.RedirectIntended` once they log in.

## Keep tenant panels authenticated

A guest belongs to no tenant, so a panel with tenants and guest access fails the boot:

```text
halogen: a guest belongs to no tenant: drop GuestAccess from the panel with tenants
```

Serve a public catalog from a panel of its own without tenants when that's the boundary your application wants. Never choose a tenant for a visitor who hasn't logged in.

## Test public and protected endpoints

::include[../../../go/examples/shop/docs/users-and-access/guest-access/tests/catalog_test.go#users-and-access/guest-access/3]{meta='title="tests/catalog_test.go"'}

Test the public resource as a guest, then a protected resource's redirect to the login page. Check that a record outside the query is a `404`, that a field a guest may not see is missing from the props, and that every write still needs a login. A public list is a read surface you chose, so keep its query and the values it shows narrow.

## See also

- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Reference: [Policy methods](policies.md)
- How-to: [Add a View page](../../resources/pages.md#view-page)
- Testing: [Test account flows](../testing/accounts.md#test-what-a-guest-reaches)
