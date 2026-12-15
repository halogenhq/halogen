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

An admin can save the orders [grouped by status](grouping.md), share the view with the team and open it by default without changing how colleagues start their day.

## Store the views

Create a table for the [saved views store](https://pkg.go.dev/halogenhq.dev/halogen/savedviews). In Shop's migrations package, which imports `context` and `go.laravel.com/schema`, register this function after the users table in the application's migration list.

::include[../../../go/examples/shop/database/migrations/migrations.go#tables/saved-views/2]{meta='title="database/migrations/migrations.go"'}

The state column stores the query and layout as JSON. The composite index covers a user's views of a resource in one panel. Deleting a user removes that user's views.

Pass the table name to `savedviews.New` and register the store on your panel before adding its resources. Run the migration before serving the lists. `halogen:doctor` checks that the table exists.

::include[../../../go/examples/shop/docs/tables/saved-views/admin/panel.go#tables/saved-views/3]{meta='title="admin/panel.go"'}

## What a view keeps

A view keeps the search, individual column searches, filters, sort levels, group, [tab](tabs.md) and page size. It also keeps column order, pins, widths, density and the visibility of toggleable columns. Applying a view puts its query in the URL. Page numbers and cursors stay out of the saved query.

Halogen checks the query and layout against the columns and controls available to the user on both save and read. If every saved filter has disappeared, the empty filter selection still suppresses default filters.

## Save, rename and set a default

Open **View**, then **Views**. Save the current list under a name. Your views appear first, followed by shared views from colleagues. Each set is in name order. You can overwrite, rename or delete your own views.

Setting a default replaces your other default for this list. When you visit the list without a query, your default takes precedence over the browser's remembered query, which the panel's links to the list carry when you have no default. An explicit URL such as `/admin/orders?tab=processing` takes precedence over either.

## Share views with the team

Set `ShareViews` on the orders resource's `halogen.Policy` to `policies.ShareOrderViews`. This ability takes no order. The user must also pass `ViewAny`. In the policies package, use `context`, `go.laravel.com/auth` and `shop/models`.

::include[../../../go/examples/shop/policies/policies.go#tables/saved-views/4]{meta='title="policies/policies.go"'}

Without the ability, users can still save private views. A colleague can apply a shared view or save a personal copy. Only the owner can change the original. A shared default remains the owner's default alone.

A tenant panel stores views under the tenant's key. Sharing stays within the tenant even if the tenant's URL slug changes.

## Leave a list without views

`WithoutSavedViews` removes **Views** and makes the list's saved-view endpoints return `404`. Use `WithoutQueryPersistence` separately to stop the browser restoring the last query. This customer list opts out of both.

::include[../../../go/examples/shop/docs/tables/saved-views/admin/customers.go#tables/saved-views/5]{meta='title="admin/customers.go"'}

## The endpoints

Each write checks list access. The orders list uses these routes.

| Request | Result |
|---|---|
| `POST /admin/orders/saved-views` | Save a view with a required name of up to 255 characters. |
| `PATCH /admin/orders/saved-views/{id}` | Rename the view, replace its state, change sharing or set the default. |
| `DELETE /admin/orders/saved-views/{id}` | Remove the view. |

A request to share without permission returns `403`. A request to rename or delete another user's view returns `404`. In a test, `halogentest.ResourceAt("/admin/orders")` provides `SaveView`, `UpdateView` and `DeleteView`. Check the menu with `halogentest.SavedView` and visit the bare URL as both users to check whose default applies.

## See also

- How-to: [Lay out filters](filter-layout.md)
- Reference: [QueryBuilder](query-builder.md)
- Reference: [Filter basics](filter-basics.md)
