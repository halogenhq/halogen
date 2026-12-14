---
title: Save and share views
description: Store named list queries and column layouts, choose per-user defaults and share views through a resource policy.
type: how-to
related:
  - tables/tabs
  - tables/layout
  - tenancy
  - testing/tables
prerequisites:
  - tables
filament: Saved views
---

Save a list's query and layout together. A staff member can open a personal default each morning or apply a colleague's shared view.

## Store the views

Generate the saved-view model and migration for your [resource lists](index.md).

```sh
laravel halogen:install --saved-views
```

The `#[halogen::saved_view(user = User)]` attribute connects the model to its owner. `Json<TableState>` holds the list settings. Separate fields identify the panel and resource and track sharing and default status.

::include[../../../rust/examples/shop/src/docs/tables/saved_views.rs#tables/saved-views/2]{meta='title="src/models/saved_view.rs"'}

Index the panel, resource and user together. Deleting the owner cascades to their views. Use `halogen:doctor` to check for missing storage.

Export `SavedView` from your models module and bring it into scope alongside `User` in `src/admin/mod.rs`. Register it with `Panel::saved_views` on the panel that serves the lists.

::include[../../../rust/examples/shop/src/docs/tables/saved_views.rs#tables/saved-views/3]{meta='title="src/admin/mod.rs"'}

## What a view keeps

The query includes global and column searches, filters, sorts, grouping, the active tab and page size. The layout keeps column visibility, order, pins, widths and density. Applying the view puts its query in the URL and omits the page and cursor.

Halogen drops unavailable names when saving and applying a view. If all its filters have disappeared, the view still suppresses the table's default filters.

## Save, rename and set a default

Open **View** and use **Views** to save, overwrite, rename or delete a view. Your own views come first, followed by shared views. Each group sorts alphabetically.

You can choose one default per list. A visit with no query applies that default before the browser's remembered query. While you navigate the list, it keeps explicit choices such as clearing the search.

## Share views with the team

On `OrderPolicy`, `view_any` admits the team. The optional `share_views` ability takes a user alone and reserves sharing for admins. Sharing requires both abilities.

::include[../../../rust/examples/shop/src/docs/tables/saved_views.rs#tables/saved-views/4]{meta='title="src/models/order.rs"'}

Colleagues can apply a shared view or save their own copy. Only the owner can change it. Editing another user's view returns `404`. On a tenant panel, sharing stays within the tenant. Views follow the tenant key through slug changes.

## Leave a list without views

In the resource's `table` method, use `Table::without_saved_views` to hide the menu and return `404` on its endpoints. Add `without_query_persistence` to stop the browser restoring the last query as well.

::include[../../../rust/examples/shop/src/docs/tables/saved_views.rs#tables/saved-views/5]

Guests have no saved-view menu.

## The endpoints

Create a view with `POST {panel}/{resource}/saved-views`. Append `/{id}` and use `PATCH` to update it or `DELETE` to remove it. Include the tenant segment on tenant panels. Requests check `view_any` and redirect back to the list. Mutations wait for in-flight requests.

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
