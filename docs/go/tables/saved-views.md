---
title: Save and share views
description: Keep a list's query and column layout under a name, set a personal default and share a view with the team.
type: how-to
related:
  - tables/grouping
  - tables/tabs
  - tables/filter-layout
  - testing/tables
prerequisites:
  - tables
filament: Saved views
---

An admin saves the orders [grouped by status](grouping.md), shares the view with the team and opens it by default, without changing how colleagues start their day.

## Store the views

Create a table for the [saved views store](https://pkg.go.dev/halogenhq.dev/halogen/savedviews). In Shop's migrations package, which imports `context` and `go.laravel.com/schema`, register this function after the users table in the application's migration list.

::include[../../../go/examples/shop/database/migrations/migrations.go#tables/saved-views/2]{meta='title="database/migrations/migrations.go"'}

The state column holds the query and the layout as JSON. The composite index covers a user's views of a resource in one panel, and deleting a user removes their views.

Pass the table's name to `savedviews.New`, and register the store on the panel before its resources. Run the migration before the panel serves the lists. `halogen:doctor` checks that the table exists.

::include[../../../go/examples/shop/docs/tables/saved-views/admin/panel.go#tables/saved-views/3]{meta='title="admin/panel.go"'}

## What a view keeps

A view keeps the [search](search.md), each column's own search, the filters, the sort's levels, the group, the [tab](tabs.md) and the page size. It keeps the columns' order, pins and widths, the density and which toggleable columns show. Applying a view puts its query in the URL. Page numbers and cursors stay out of the saved query.

The server checks the query and the layout against the columns and controls that the user has, when a view is saved and when it's read. When every saved filter has gone, the empty selection still keeps the default filters off.

## Save, rename and set a default

Open **View**, then **Views**, and save the current list under a name. Your views come first, then the views that colleagues share, each set in name order. You can overwrite, rename and delete your own.

Setting a default replaces your other default for the list. A visit to the list without a query opens your default, ahead of the browser's remembered query, which the panel's links to the list carry when you have no default. An explicit URL such as `/admin/orders?tab=processing` wins over both.

## Share views with the team

Set `ShareViews` on the orders resource's `halogen.Policy` to `policies.ShareOrderViews`, an ability that takes no order. The user must pass `ViewAny` too. The policies package imports `context`, `go.laravel.com/auth` and `shop/models`.

::include[../../../go/examples/shop/policies/policies.go#tables/saved-views/4]{meta='title="policies/policies.go"'}

Without the ability, a user still saves private views. A colleague applies a shared view or saves a copy of it, and only the owner changes the original. A shared default stays the owner's alone.

A tenant panel keeps the views under the tenant's key, so sharing stays within the tenant even when its URL slug changes.

## Leave a list without views

`WithoutSavedViews` removes **Views**, and the list's saved-view endpoints answer `404`. `WithoutQueryPersistence` stops the browser from restoring the last query, apart from views. This customers' list opts out of both.

::include[../../../go/examples/shop/docs/tables/saved-views/admin/customers.go#tables/saved-views/5]{meta='title="admin/customers.go"'}

## The endpoints

Each write checks list access. The orders list takes these routes:

| Request | Result |
|---|---|
| `POST /admin/orders/saved-views` | Saves a view, with a required name of up to 255 characters. |
| `PATCH /admin/orders/saved-views/{id}` | Renames the view, replaces its state, changes its sharing or sets the default. |
| `DELETE /admin/orders/saved-views/{id}` | Removes the view. |

A request to share without the ability answers `403`, and one that renames or deletes another user's view `404`. In a test, `halogentest.ResourceAt("/admin/orders")` gives `SaveView`, `UpdateView` and `DeleteView`. `halogentest.SavedView` finds a view in the menu, and a visit to the bare URL as each user shows whose default applies.

## See also

- How-to: [Search a table](search.md)
- How-to: [Lay out filters](filter-layout.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)
