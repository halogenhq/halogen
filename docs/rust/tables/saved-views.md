---
title: Save and share views
description: Store named list queries and column layouts, choose per-user defaults and share views through a resource policy.
type: how-to
related:
  - tables/tabs
  - tables/layout
  - users-and-access/tenancy
  - testing/tables
prerequisites:
  - tables
filament: Saved views
---

Save a list's query and layout together, so a staff member opens a personal default each morning or applies a colleague's shared view.

## Store the views

Generate the saved-view model and its migration for your [resource lists](index.md).

```sh
laravel halogen:install --saved-views
```

The model derives `halogen::SavedViewStore` after its `#[model(..)]`. The derive implements `halogen::store::SavedViewStore` with queries that each filter by the owner's key, and the owner is `crate::models::User`. When the panel's users are another model, name it with `#[saved_view(user = Member)]`. `Json<TableState>` holds the list's settings, and the other fields name the panel and the resource and keep the view's sharing and default.

::include[../../../rust/examples/shop/docs/tables/src/saved_views.rs#tables/saved-views/2]{meta='title="src/models/saved_view.rs"'}

The migration indexes the panel, the resource and the user together, and deleting the owner deletes their views. `halogen:doctor` reports a missing table.

Export `SavedView` from your models module and bring it into scope beside `User` in `src/admin/mod.rs`. `Panel::saved_views` registers it on the panel that serves the lists.

::include[../../../rust/examples/shop/docs/tables/src/saved_views.rs#tables/saved-views/3]{meta='title="src/admin/mod.rs"'}

## What a view keeps

The query holds the global and column searches, the filters, the sorts, the grouping, the open tab and the page size. The layout holds the columns' visibility, order, pins and widths, and the density. Applying a view puts its query in the URL, without the page or the cursor.

When it saves or applies a view, Halogen drops the names that the table lacks. A view whose filters have all gone still keeps the table's default filters off.

## Save, rename and set a default

Open **View** and use **Views** to save, overwrite, rename or delete a view. Your own views come first, then the shared ones, each group in alphabetical order.

Each list takes one default. A visit without a query applies it before the query that the browser remembers, and your own choices while you move through the list, such as a cleared search, stay. In a list without a default, the panel's links to it carry the remembered query.

## Share views with the team

On `OrderPolicy`, `view_any` admits the team, and the optional `share_views`, which takes the user alone, keeps sharing to the admins. Sharing needs both abilities.

::include[../../../rust/examples/shop/docs/tables/src/saved_views.rs#tables/saved-views/4]{meta='title="src/models/order.rs"'}

Colleagues apply a shared view or save their own copy of it, and only its owner changes it: a change to another user's view answers `404`. On a panel with tenants, a view is shared within its tenant, and follows the tenant's key when its slug changes.

## Leave a list without views

In the resource's `table` method, `Table::without_saved_views` hides the menu and answers its endpoints with a `404`. Add `without_query_persistence` to keep the browser from restoring the last query too.

::include[../../../rust/examples/shop/docs/tables/src/saved_views.rs#tables/saved-views/5]

Guests have no Views menu.

## The endpoints

`POST {panel}/{resource}/saved-views` creates a view, and `PATCH` or `DELETE` on `/{id}` changes or deletes one, under the tenant's segment on a panel with tenants. Each request checks `view_any` and redirects back to the list, and a change waits for the requests in flight.

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)
